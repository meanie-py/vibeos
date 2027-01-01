//! The integrator's hold on new builds (`BUILD-HOLD`), looked at again once a build has its place.
//!
//! A lane looks before it starts a build. But one that had passed that look waited for its place
//! when 552's hold came, and built beside it (20261231-235455).
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
use vibeos_build::Result;

const AGAIN: Duration = Duration::from_secs(5);

/// What the hold says, if it keeps this build back: not the integrator's own or one that has the
/// slot (`VIBEOS_IN_HOLD=1`), and not a test with a lock folder of its own, unless it names its
/// hold (`VIBEOS_BUILD_HOLD`).
pub fn held_back(env: &BTreeMap<String, String>) -> Option<String> {
    let set = |name| env.get(name).is_some_and(|v| !v.is_empty());
    if env.get("VIBEOS_IN_HOLD").is_some_and(|v| v == "1")
        || env
            .get("VIBEOS_JOB_CLASS")
            .is_some_and(|c| c == "integration")
        || (set("VIBEOS_HOSTLOCK_DIR") && !set("VIBEOS_BUILD_HOLD"))
    {
        return None;
    }
    let file = env.get("VIBEOS_BUILD_HOLD").map_or_else(
        || {
            Path::new(env.get("HOME").map_or("", String::as_str))
                .join("vibeos-rust-staging/handoff/BUILD-HOLD")
        },
        PathBuf::from,
    );
    fs::read_to_string(file)
        .ok()
        .map(|reason| reason.trim().to_owned())
}

/// Takes a place with `take` while no hold is set. One that came during the wait for it gives the
/// place back, so that nobody waits for a build that stands still, and takes it again afterwards.
pub fn place<T>(
    env: &BTreeMap<String, String>,
    pause: &mut dyn FnMut(Duration),
    say: &mut dyn FnMut(String),
    take: &mut dyn FnMut() -> Result<T>,
) -> Result<T> {
    let mut said = String::new();
    loop {
        while let Some(reason) = held_back(env) {
            if said != reason {
                say(format!(
                    "waiting: the integrator holds new builds: {reason}"
                ));
                said = reason;
            }
            pause(AGAIN);
        }
        let got = take()?;
        if held_back(env).is_none() {
            return Ok(got);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    fn env(of: &[(&str, &str)]) -> BTreeMap<String, String> {
        of.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn a_hold_is_for_lanes_without_the_slot() {
        let t = tempfile::tempdir().unwrap();
        let hold = t.path().join("vibeos-rust-staging/handoff/BUILD-HOLD");
        fs::create_dir_all(hold.parent().unwrap()).unwrap();
        let home = ("HOME", t.path().to_str().unwrap());
        assert_eq!(held_back(&env(&[home])), None);
        fs::write(&hold, "batch 552\n").unwrap();
        for lane in [
            env(&[home]),
            env(&[home, ("VIBEOS_JOB_CLASS", "background")]),
            env(&[home, ("VIBEOS_IN_HOLD", "")]),
        ] {
            assert_eq!(held_back(&lane).as_deref(), Some("batch 552"));
        }
        for free in [
            ("VIBEOS_IN_HOLD", "1"),
            ("VIBEOS_JOB_CLASS", "integration"),
            ("VIBEOS_HOSTLOCK_DIR", "/x"),
        ] {
            assert_eq!(held_back(&env(&[home, free])), None, "{free:?}");
        }
        let named = env(&[
            ("VIBEOS_HOSTLOCK_DIR", "/x"),
            ("VIBEOS_BUILD_HOLD", hold.to_str().unwrap()),
        ]);
        assert_eq!(held_back(&named).as_deref(), Some("batch 552"));
    }

    #[test]
    fn a_hold_that_comes_while_a_build_waits_for_its_place_still_keeps_it_back() {
        let t = tempfile::tempdir().unwrap();
        let hold = t.path().join("hold");
        let env = env(&[("VIBEOS_BUILD_HOLD", hold.to_str().unwrap())]);
        let (place_of, takes, pauses) = (Rc::new(()), Cell::new(0), Cell::new(0));
        let mut said = vec![];
        let got = place(
            &env,
            &mut |_| {
                assert_eq!(
                    Rc::strong_count(&place_of),
                    1,
                    "the place is free meanwhile"
                );
                pauses.set(pauses.get() + 1);
                if pauses.get() == 3 {
                    fs::remove_file(&hold).unwrap();
                }
            },
            &mut |l| said.push(l),
            &mut || {
                takes.set(takes.get() + 1);
                if takes.get() == 1 {
                    fs::write(&hold, "batch 552\n").unwrap();
                }
                Ok(place_of.clone())
            },
        )
        .unwrap();
        assert_eq!(
            (Rc::strong_count(&got), takes.get(), pauses.get()),
            (2, 2, 3)
        );
        assert_eq!(
            said,
            ["waiting: the integrator holds new builds: batch 552"]
        );
        // Without one it is taken at once, and an error ends it.
        place(
            &env,
            &mut |_| panic!("no hold"),
            &mut |_| panic!("no hold"),
            &mut || Ok(()),
        )
        .unwrap();
        assert!(place(&env, &mut |_| (), &mut |_| (), &mut || Err::<(), _>(
            "full".into()
        ))
        .is_err());
    }
}
