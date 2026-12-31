//! What became of each upstream change, and how far each stream has come: the two files behind
//! `tools/codegen upstream ledger` and `upstream advance`. No git here.
//!
//! `tools/upstream/ledger.toml` has one entry per change (in the Wine stream per change and
//! module: one Wine commit can touch several of our modules, each with a cursor of its own).
//! `tools/upstream/baseline.toml` has the cursors. A cursor says "everything up to here is
//! ported, declined or pending in the ledger", so it moves only when that is so: `unsettled`.
use crate::upstream::Stream;
use std::collections::BTreeMap;
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ported,
    Declined,
    /// Still owed. The cursor may pass it, and `upstream pending` goes on listing it.
    Pending,
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Status::Ported => "ported",
            Status::Declined => "declined",
            Status::Pending => "pending",
        }
    }
    pub fn parse(s: &str) -> Result<Status, String> {
        [Status::Ported, Status::Declined, Status::Pending]
            .into_iter()
            .find(|k| k.name() == s)
            .ok_or_else(|| format!("unknown outcome {s:?} (ported | declined | pending)"))
    }
}

/// Stream, module (empty for ReactOS), full upstream commit id.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub stream: String,
    pub module: String,
    pub change: String,
}

impl Key {
    pub fn new(stream: Stream, module: &str, change: &str) -> Key {
        Key {
            stream: stream.name().into(),
            module: module.into(),
            change: change.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub status: Status,
    pub date: String,
    pub subject: String,
    /// Our commit that has the change.
    pub commit: Option<String>,
    pub why: Option<String>,
}

impl Entry {
    /// A port names its commit; the other two name a reason.
    fn check(&self) -> Result<(), String> {
        let blank = |s: &Option<String>| s.as_deref().is_none_or(|t| t.trim().is_empty());
        match self.status {
            Status::Ported if blank(&self.commit) => {
                Err("ported needs --commit <our commit>".into())
            }
            Status::Declined if blank(&self.why) => Err("declined needs --why <reason>".into()),
            Status::Pending if blank(&self.why) => Err("pending needs --why <what is owed>".into()),
            Status::Declined | Status::Pending if self.commit.is_some() => {
                Err(format!("{} takes no --commit", self.status.name()))
            }
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ledger(BTreeMap<Key, Entry>);

const LEDGER_HEAD: &str = "\
# What became of each upstream change. Written by `tools/codegen upstream ledger`; don't edit.
";

impl Ledger {
    pub fn parse(text: &str) -> Result<Ledger, String> {
        let v: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut out = Ledger::default();
        for (name, rows) in &v {
            if name != "change" {
                return Err(format!("unknown table {name:?}"));
            }
            for row in rows
                .as_array()
                .ok_or("`change` is not an array of tables")?
            {
                let row = row.as_table().ok_or("a change is not a table")?;
                let known = [
                    "stream", "module", "change", "status", "date", "subject", "commit", "why",
                ];
                if let Some(k) = row.keys().find(|k| !known.contains(&k.as_str())) {
                    return Err(format!("unknown key {k:?}"));
                }
                let opt = |k: &str| match row.get(k) {
                    None => Ok(None),
                    Some(v) => v
                        .as_str()
                        .map(|s| Some(s.to_string()))
                        .ok_or(format!("{k} is not a string")),
                };
                let need = |k: &str| opt(k)?.ok_or(format!("a change has no {k}"));
                let stream = Stream::parse(&need("stream")?)?;
                let key = Key::new(
                    stream,
                    &opt("module")?.unwrap_or_default(),
                    &need("change")?,
                );
                let entry = Entry {
                    status: Status::parse(&need("status")?)?,
                    date: need("date")?,
                    subject: need("subject")?,
                    commit: opt("commit")?,
                    why: opt("why")?,
                };
                if out.0.contains_key(&key) {
                    return Err(format!("{} is there twice", key.change));
                }
                out.set(key, entry)?;
            }
        }
        Ok(out)
    }

    /// Records an outcome. A later one replaces the earlier (`pending` becomes `ported`).
    pub fn set(&mut self, key: Key, entry: Entry) -> Result<(), String> {
        entry.check().map_err(|e| format!("{}: {e}", key.change))?;
        if (key.stream == Stream::Wine.name()) == key.module.is_empty() {
            return Err(format!(
                "{}: a Wine change belongs to a module, a ReactOS change to none",
                key.change
            ));
        }
        self.0.insert(key, entry);
        Ok(())
    }

    pub fn get(&self, key: &Key) -> Option<&Entry> {
        self.0.get(key)
    }

    /// The entries still owed in one stream (and module).
    pub fn owed(&self, stream: Stream, module: &str) -> Vec<(&Key, &Entry)> {
        let mut v: Vec<_> = self
            .0
            .iter()
            .filter(|(k, e)| {
                k.stream == stream.name() && k.module == module && e.status == Status::Pending
            })
            .collect();
        v.sort_by_key(|(k, e)| (&e.date, &k.change));
        v
    }

    /// Those of `changes` that have no entry.
    pub fn unsettled<'a>(&self, stream: Stream, module: &str, changes: &[&'a str]) -> Vec<&'a str> {
        changes
            .iter()
            .copied()
            .filter(|c| self.get(&Key::new(stream, module, c)).is_none())
            .collect()
    }

    pub fn render(&self) -> String {
        let mut rows: Vec<_> = self.0.iter().collect();
        rows.sort_by_key(|(k, e)| (&k.stream, &k.module, &e.date, &k.change));
        let mut out = String::from(LEDGER_HEAD);
        for (k, e) in rows {
            out.push_str("\n[[change]]\n");
            let fields = [
                ("stream", Some(&k.stream)),
                ("module", Some(&k.module).filter(|m| !m.is_empty())),
                ("change", Some(&k.change)),
                ("date", Some(&e.date)),
                ("subject", Some(&e.subject)),
                ("status", Some(&e.status.name().to_string())),
                ("commit", e.commit.as_ref()),
                ("why", e.why.as_ref()),
            ];
            for (name, value) in fields {
                if let Some(v) = value {
                    let _ = writeln!(out, "{name} = {}", quote(v));
                }
            }
        }
        out
    }
}

/// `baseline.toml` with one cursor moved. Everything else in the file stays as it is; a module
/// that has none yet gets its table at the end.
pub fn with_cursor(
    text: &str,
    stream: Stream,
    module: &str,
    cursor: &str,
) -> Result<String, String> {
    let table = match stream {
        Stream::ReactOs => "[reactos]".to_string(),
        Stream::Wine => format!("[wine.{}]", quote(module)),
    };
    let line = format!("cursor = {}", quote(cursor));
    let mut out: Vec<String> = Vec::new();
    let (mut inside, mut done) = (false, false);
    for l in text.lines() {
        if l.starts_with('[') {
            if inside && !done {
                return Err(format!("{table} has no cursor line"));
            }
            inside = l.trim_end() == table;
        }
        if inside && !done && l.split('=').next().is_some_and(|k| k.trim() == "cursor") {
            out.push(line.clone());
            done = true;
        } else {
            out.push(l.to_string());
        }
    }
    if inside && !done {
        return Err(format!("{table} has no cursor line"));
    }
    if !done {
        if out.is_empty() {
            out.push("# How far each upstream has come. `tools/codegen upstream advance` moves the cursors.".into());
        }
        out.extend([String::new(), table, line]);
    }
    let new = out.join("\n") + "\n";
    toml::from_str::<toml::Table>(&new).map_err(|e| e.to_string())?;
    Ok(new)
}

/// A TOML basic string.
fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(status: Status, commit: Option<&str>, why: Option<&str>) -> Entry {
        Entry {
            status,
            date: "2026-12-18".into(),
            subject: "[NTUSER] \"x\" \\ y\tz".into(),
            commit: commit.map(Into::into),
            why: why.map(Into::into),
        }
    }

    #[test]
    fn what_is_written_reads_back() {
        let mut l = Ledger::default();
        l.set(
            Key::new(Stream::ReactOs, "", "aa"),
            entry(Status::Ported, Some("11"), None),
        )
        .unwrap();
        l.set(
            Key::new(Stream::Wine, "dll/win32/msi", "bb"),
            entry(Status::Declined, None, Some("no use")),
        )
        .unwrap();
        l.set(
            Key::new(Stream::Wine, "dll/win32/sxs", "bb"),
            entry(Status::Pending, None, Some("later")),
        )
        .unwrap();
        assert_eq!(Ledger::parse(&l.render()).unwrap(), l);
    }

    #[test]
    fn an_outcome_needs_its_evidence() {
        let mut l = Ledger::default();
        let k = Key::new(Stream::ReactOs, "", "aa");
        assert!(l
            .set(k.clone(), entry(Status::Ported, None, Some("done")))
            .is_err());
        assert!(l
            .set(k.clone(), entry(Status::Declined, None, Some(" ")))
            .is_err());
        assert!(l
            .set(k.clone(), entry(Status::Pending, None, None))
            .is_err());
        assert!(l
            .set(k, entry(Status::Declined, Some("11"), Some("no")))
            .is_err());
        assert!(l
            .set(
                Key::new(Stream::Wine, "", "aa"),
                entry(Status::Ported, Some("1"), None)
            )
            .is_err());
    }

    #[test]
    fn unsettled_and_owed_are_per_module() {
        let mut l = Ledger::default();
        l.set(
            Key::new(Stream::Wine, "a/msi", "bb"),
            entry(Status::Pending, None, Some("later")),
        )
        .unwrap();
        assert_eq!(l.unsettled(Stream::Wine, "a/msi", &["bb", "cc"]), ["cc"]);
        assert_eq!(l.unsettled(Stream::Wine, "a/sxs", &["bb"]), ["bb"]);
        assert_eq!(l.owed(Stream::Wine, "a/msi").len(), 1);
        assert!(l.owed(Stream::Wine, "a/sxs").is_empty());
        l.set(
            Key::new(Stream::Wine, "a/msi", "bb"),
            entry(Status::Ported, Some("1"), None),
        )
        .unwrap();
        assert!(l.owed(Stream::Wine, "a/msi").is_empty());
    }

    #[test]
    fn unknown_or_double_rows_stop() {
        let row = "[[change]]\nstream = \"reactos\"\nchange = \"aa\"\ndate = \"d\"\nsubject = \"s\"\nstatus = \"declined\"\nwhy = \"w\"\n";
        assert!(Ledger::parse(row).is_ok());
        assert!(Ledger::parse(&format!("{row}{row}"))
            .unwrap_err()
            .contains("twice"));
        assert!(Ledger::parse(&format!("{row}wy = \"typo\"\n"))
            .unwrap_err()
            .contains("wy"));
    }

    #[test]
    fn a_cursor_moves_and_the_rest_stays() {
        let t = with_cursor("", Stream::ReactOs, "", "aaa").unwrap();
        let t = with_cursor(&t, Stream::Wine, "dll/win32/msi", "wine-10.0").unwrap();
        let t = format!("{t}winesync = \"Wine-10.0\"\n");
        let u = with_cursor(&t, Stream::Wine, "dll/win32/msi", "wine-12.0").unwrap();
        assert_eq!(u, t.replace("wine-10.0", "wine-12.0"));
        let u = with_cursor(&u, Stream::ReactOs, "", "bbb").unwrap();
        assert!(
            u.contains("[reactos]\ncursor = \"bbb\"\n") && u.contains("winesync = \"Wine-10.0\"")
        );
        assert!(with_cursor("[reactos]\nx = 1\n", Stream::ReactOs, "", "a").is_err());
    }
}
