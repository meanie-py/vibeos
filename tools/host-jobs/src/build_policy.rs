//! Shared capacity contract. Admission remains owned by the existing broker.
pub const VERSION: usize = 1;
pub const FIELDS: [&str; 5] = [
    "version",
    "leases",
    "max_builds",
    "ninja_jobs",
    "cargo_jobs",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capacity {
    pub version: usize,
    pub leases: usize,
    pub max_builds: usize,
    pub ninja_jobs: usize,
    pub cargo_jobs: usize,
}
pub fn positive(key: &str, value: &str) -> Result<usize, String> {
    value
        .parse::<usize>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("{key} must be positive"))
}
impl Capacity {
    pub fn new(values: [usize; 5]) -> Result<Self, String> {
        let [version, leases, max_builds, ninja_jobs, cargo_jobs] = values;
        if values.contains(&0) || version != VERSION || leases % max_builds != 0 || cargo_jobs != 1
        {
            return Err("invalid host build policy".into());
        }
        max_builds
            .checked_mul(ninja_jobs)
            .ok_or("host build job budget overflows")?;
        Ok(Self {
            version,
            leases,
            max_builds,
            ninja_jobs,
            cargo_jobs,
        })
    }
    pub fn trial(rollback: bool) -> Self {
        Self::new(if rollback {
            [VERSION, 4, 2, 6, 1]
        } else {
            [VERSION, 6, 3, 6, 1]
        })
        .unwrap()
    }
    pub fn slots(self) -> usize {
        self.max_builds * self.ninja_jobs
    }
    pub fn build_leases(self) -> usize {
        self.leases / self.max_builds
    }
    pub fn values(self) -> [usize; 5] {
        [
            self.version,
            self.leases,
            self.max_builds,
            self.ninja_jobs,
            self.cargo_jobs,
        ]
    }
}
/// The active host policy for a broker whose binary or cwd is in `starts` (the binary lives
/// in `<worktree>/.cache/host-jobs/`): `VIBEOS_BUILD_POLICY_DIR`, else the MAIN worktree's `build-policy.json`, the same file `vibeos-cli build` reads. `None` when there
/// is no policy; an unreadable or invalid one is an error, as it is for the build.
///
/// Why the broker reads it itself: `vibeos-cli build` exports the policy as
/// `VIBEOS_HOST_JOB_SLOTS`, but check, check-tooling and every other brokered command did
/// not, so their tickets fell back to `available_parallelism` (24) and were dispatched under
/// a 24-slot limit beside builds held to the policy's 18. They filled slots 18-23 and the
/// builds' own room read zero (control-plane, 2026-12-08 12:00: "24/18 CPU slots held").
pub fn active(starts: &[std::path::PathBuf]) -> Result<Option<Capacity>, String> {
    let dir = match std::env::var_os("VIBEOS_BUILD_POLICY_DIR").filter(|s| !s.is_empty()) {
        Some(d) => std::path::PathBuf::from(d),
        None => match starts
            .iter()
            .find_map(|s| s.ancestors().find(|d| d.join(".git").exists()))
        {
            Some(w) => main_worktree(w),
            None => return Ok(None),
        },
    };
    let path = dir.join("build-policy.json");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !path.is_symlink() => {
            return Ok(None)
        }
        Err(e) => {
            return Err(format!(
                "unreadable host build policy: {}: {e}",
                path.display()
            ))
        }
    };
    parse(&text)
        .map(Some)
        .map_err(|e| format!("{e}: {}", path.display()))
}
/// `build-policy.json`: exactly the five integer fields.
fn parse(text: &str) -> Result<Capacity, String> {
    let body = text.trim();
    let body = body
        .strip_prefix('{')
        .and_then(|b| b.strip_suffix('}'))
        .ok_or("invalid host build policy")?;
    let mut values = [None; 5];
    for entry in body.split(',') {
        let (key, value) = entry.split_once(':').ok_or("invalid host build policy")?;
        let key = key
            .trim()
            .strip_prefix('"')
            .and_then(|k| k.strip_suffix('"'));
        let at = FIELDS
            .iter()
            .position(|f| Some(*f) == key)
            .ok_or("invalid host build policy")?;
        let n = value
            .trim()
            .parse::<usize>()
            .map_err(|_| "invalid host build policy")?;
        if values[at].replace(n).is_some() {
            return Err("invalid host build policy".into());
        }
    }
    let mut out = [0; 5];
    for (slot, value) in out.iter_mut().zip(values) {
        *slot = value.ok_or("invalid host build policy")?;
    }
    Capacity::new(out)
}
/// The main worktree of `worktree`: itself, or the parent of the `.git` its gitfile points into.
fn main_worktree(worktree: &std::path::Path) -> std::path::PathBuf {
    let Ok(text) = std::fs::read_to_string(worktree.join(".git")) else {
        return worktree.to_owned();
    };
    let Some(gitdir) = text.trim().strip_prefix("gitdir:") else {
        return worktree.to_owned();
    };
    std::path::Path::new(gitdir.trim())
        .ancestors()
        .skip(1)
        .find(|p| p.file_name().is_some_and(|n| n == ".git"))
        .and_then(|p| p.parent())
        .map_or_else(|| worktree.to_owned(), |p| p.to_owned())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn policy_file_parses_exactly_the_five_fields() {
        let ok = "{\n  \"version\": 1,\n  \"leases\": 6,\n  \"max_builds\": 3,\n  \"ninja_jobs\": 6,\n  \"cargo_jobs\": 1\n}\n";
        assert_eq!(parse(ok).unwrap().slots(), 18);
        assert_eq!(parse(ok).unwrap().leases, 6);
        for bad in [
            "{\"version\": 1}",
            "{\"version\":1,\"leases\":6,\"max_builds\":3,\"ninja_jobs\":6,\"cargo_jobs\":1,\"x\":1}",
            "{\"version\":1,\"leases\":6,\"max_builds\":3,\"ninja_jobs\":6,\"leases\":1}",
            "{\"version\":1,\"leases\":-6,\"max_builds\":3,\"ninja_jobs\":6,\"cargo_jobs\":1}",
            "[]",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn a_linked_worktree_resolves_to_the_main_one() {
        let root = std::env::temp_dir().join(format!("hj-policy-{}", std::process::id()));
        let main = root.join("main");
        let lane = root.join("lane");
        std::fs::create_dir_all(main.join(".git/worktrees/lane")).unwrap();
        std::fs::create_dir_all(&lane).unwrap();
        std::fs::write(
            lane.join(".git"),
            format!("gitdir: {}\n", main.join(".git/worktrees/lane").display()),
        )
        .unwrap();
        assert_eq!(main_worktree(&lane), main);
        assert_eq!(main_worktree(&main), main);
        std::fs::remove_dir_all(&root).unwrap();
    }
    #[test]
    fn capacity_and_numeric_refusals() {
        assert_eq!(Capacity::trial(false).slots(), 18);
        assert_eq!(Capacity::trial(false).build_leases(), 2);
        assert_eq!(Capacity::trial(true).slots(), 12);
        for value in [
            [2, 6, 3, 6, 1],
            [1, 5, 3, 6, 1],
            [1, 6, 0, 6, 1],
            [1, 6, 3, 6, 2],
            [1, usize::MAX, usize::MAX, 2, 1],
        ] {
            assert!(Capacity::new(value).is_err());
        }
        for text in ["", "0", "-1", "true", "1.0"] {
            assert!(positive("slots", text).is_err());
        }
    }
}
