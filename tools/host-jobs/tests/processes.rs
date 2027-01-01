use std::{
    fs,
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
// Keep a private process group alive until the fixture's ownership pipe closes.
// A panic or a killed Cargo/test parent must not leave barrier waiters holding
// the outer subprocess's captured stdout/stderr open.
struct Fixture(PathBuf, Child);
impl Fixture {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "host-jobs-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&p).unwrap();
        let guard = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "fixture_process_guard", "--nocapture"])
            .env("VIBEOS_HOST_JOBS_FIXTURE_GUARD", "1")
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        Self(p, guard)
    }
    fn command(&self) -> Command {
        self.command_for(env!("CARGO_BIN_EXE_host-jobs"))
    }
    fn command_for(&self, program: impl AsRef<std::ffi::OsStr>) -> Command {
        let mut c = Command::new(program);
        c.process_group(self.1.id() as i32)
            .env("VIBEOS_HOSTLOCK_DIR", &self.0)
            .env("VIBEOS_HOST_JOB_SLOTS", "2")
            .env("VIBEOS_HOST_LINK_SLOTS", "1")
            .env("VIBEOS_HOST_MEMORY_MIB", "1024")
            .env("VIBEOS_HOST_JOB_MEMORY_MIB", "4")
            .env("VIBEOS_HOST_MEMORY_HEADROOM_MIB", "0")
            .env_remove("VIBEOS_HOST_JOB_HELD")
            .env_remove("VIBEOS_INNER_RUSTC_WRAPPER")
            // Hermetic class: the gate runs this suite with VIBEOS_JOB_CLASS=integration,
            // which silently turned every unlabelled job here into a landing job. A test
            // that wants a class sets it on the command explicitly.
            .env_remove("VIBEOS_JOB_CLASS")
            .env_remove("VIBEOS_HOST_JOB_LAND_RESERVE");
        c
    }
    fn spawn(&self, kind: &str, name: &str) -> Child {
        self.command()
            .args([
                "--kind",
                kind,
                "--",
                "sh",
                "-c",
                &format!(
                    "touch '{}'; while test ! -f '{}'; do sleep .02; done",
                    self.0.join(name).display(),
                    self.0.join(format!("release-{name}")).display()
                ),
            ])
            .spawn()
            .unwrap()
    }
    fn wait(&self, name: &str) {
        let mut end = test_budget::fixed(Duration::from_secs(10));
        while !self.0.join(name).exists() {
            end.check(|| format!("missing {name}"));
            thread::sleep(Duration::from_millis(10));
        }
    }
    fn release(&self, name: &str, c: &mut Child) {
        fs::write(self.0.join(format!("release-{name}")), "").unwrap();
        assert!(c.wait().unwrap().success());
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        drop(self.1.stdin.take());
        let _ = self.1.wait();
        let _ = fs::remove_dir_all(&self.0);
    }
}
/// A `--cpus N` job on a 4-slot broker with no land reserve: it writes the width it was
/// granted (the argv placeholder, then VIBEOS_HOST_JOB_CPUS) to `<name>.width`, touches
/// `<name>`, and holds until released.
fn spawn_wide(f: &Fixture, cpus: &str, name: &str) -> Child {
    f.command()
        .env("VIBEOS_HOST_JOB_SLOTS", "4")
        .env("VIBEOS_HOST_JOB_LAND_RESERVE", "0")
        .args(["--kind", "lint", "--cpus", cpus, "--", "sh", "-c"])
        .arg(format!(
            "echo \"$0 $VIBEOS_HOST_JOB_CPUS\" > '{w}'; touch '{n}'; while test ! -f '{r}'; do sleep .02; done",
            w = f.0.join(format!("{name}.width")).display(),
            n = f.0.join(name).display(),
            r = f.0.join(format!("release-{name}")).display()
        ))
        .arg("@HOST_JOB_CPUS@")
        .spawn()
        .unwrap()
}
#[test]
fn a_weighted_job_holds_its_width_and_others_wait_for_whole_slots() {
    let f = Fixture::new();
    let absent = |name: &str| {
        thread::sleep(Duration::from_millis(150));
        assert!(
            !f.0.join(name).exists(),
            "{name} started over the slot budget"
        );
    };
    let mut a = spawn_wide(&f, "1", "a");
    f.wait("a");
    let mut w = spawn_wide(&f, "3", "w");
    f.wait("w");
    assert_eq!(
        fs::read_to_string(f.0.join("w.width")).unwrap().trim(),
        "3 3"
    );
    // 1 + 3 = 4 of 4: a one-slot job waits for a.
    let mut b = spawn_wide(&f, "1", "b");
    absent("b");
    f.release("a", &mut a);
    f.wait("b");
    // w (3) + b (1) hold all 4: a 2-wide job needs w's slots, not just b's one.
    let mut x = spawn_wide(&f, "2", "x");
    absent("x");
    f.release("b", &mut b);
    absent("x");
    f.release("w", &mut w);
    f.wait("x");
    f.release("x", &mut x);
    // Wider than the pool is clamped to it, not refused and not over-granted.
    let mut z = spawn_wide(&f, "99", "z");
    f.wait("z");
    assert_eq!(
        fs::read_to_string(f.0.join("z.width")).unwrap().trim(),
        "4 4"
    );
    f.release("z", &mut z);
}
#[test]
fn a_waiting_wide_job_keeps_freed_slots_from_the_jobs_behind_it() {
    // Without the hold, `late` takes a free slot at once and every slot that frees goes to
    // whatever is behind `wide`, so under load it only ever starts narrowed, at aging.
    let f = Fixture::new();
    let mut a = spawn_wide(&f, "1", "a");
    f.wait("a");
    let mut b = spawn_wide(&f, "1", "b");
    f.wait("b");
    // 2 of 4 busy: the 4-wide job waits, holding the two free slots.
    let mut wide = spawn_wide(&f, "4", "wide");
    thread::sleep(Duration::from_millis(150));
    assert!(!f.0.join("wide").exists(), "wide started narrowed before aging");
    let mut late = spawn_wide(&f, "1", "late");
    // The dispatcher says when `late` waits behind the hold; on a busy host it takes a while to ask.
    let mut last = String::new();
    for _ in 0..1000 {
        last = fs::read_to_string(f.0.join("dispatch-last.json")).unwrap_or_default();
        if last.contains("\"behind_wide_hold\":1") {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    assert!(last.contains("\"behind_wide_hold\":1"), "{last}");
    thread::sleep(Duration::from_millis(150)); // the times checked below count on it
    assert!(
        !f.0.join("late").exists(),
        "late took a slot wide was gathering"
    );
    assert!(last.contains("\"held_for_wide\":2,"), "{last}");
    assert!(
        last.contains("\"free_cpus\":0,"),
        "held slots are not free: {last}"
    );
    f.release("a", &mut a);
    thread::sleep(Duration::from_millis(150));
    assert!(!f.0.join("late").exists(), "late took the slot a freed");
    f.release("b", &mut b);
    f.wait("wide");
    assert_eq!(
        fs::read_to_string(f.0.join("wide.width")).unwrap().trim(),
        "4 4",
        "wide gathered its full width"
    );
    thread::sleep(Duration::from_millis(150));
    assert!(!f.0.join("late").exists(), "late started over the slot budget");
    f.release("wide", &mut wide);
    f.wait("late");
    f.release("late", &mut late);
    // The record says what each waited for, and what the hold cost: two or three slots for as
    // long as `wide` waited, and at least one that `late` wanted.
    let metrics = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let field = |line: &str, key: &str| -> u64 {
        let rest = line.split(&format!("\"{key}\":")).nth(1).unwrap_or_else(|| panic!("{key}: {line}"));
        rest[..rest.find([',', '}']).unwrap()].parse().unwrap()
    };
    let of = |name: &str| {
        metrics.lines().find(|l| l.contains(&format!("{name}.width"))).unwrap_or_else(|| panic!("{metrics}"))
    };
    let (w, l) = (of("wide"), of("late"));
    let held = field(w, "held_ms");
    assert!(held >= 300, "{w}");
    assert!(field(w, "held_slot_ms") >= 2 * held, "{w}");
    assert!(field(w, "held_wanted_slot_ms") >= 150, "{w}");
    assert!(field(l, "behind_wide_hold") >= 300, "{l}");
    assert!(field(l, "cpus_full") >= 100, "wide's own run is not a hold: {l}");
    // The reasons add up to the queue time, less the moment between grant and start.
    let reasons = w.split("\"wait_ms\":{").nth(1).unwrap().split('}').next().unwrap();
    let total: u64 = reasons.split(',').map(|kv| kv.rsplit(':').next().unwrap().parse::<u64>().unwrap()).sum();
    let queued = field(w, "queue_ms");
    assert!(total <= queued && queued - total < 1_500, "{total} of {queued}: {w}");
    assert!(!of("a").contains("held_ms"), "a job that never held says nothing: {}", of("a"));
}
#[test]
fn an_edge_tags_its_children_so_its_cache_workers_are_measured() {
    // sccache forwards the request's environment to the compiler it runs in its server, so
    // the marker is what attributes that worker's memory to this edge.
    let f = Fixture::new();
    for kind in ["edge", "lint"] {
        let out = f.0.join(format!("{kind}.marker"));
        let status = f
            .command()
            .args(["--kind", kind, "--", "sh", "-c"])
            .arg(format!(
                "printf %s \"$VIBEOS_HOST_MEMORY_REQUEST\" > '{}'",
                out.display()
            ))
            .status()
            .unwrap();
        assert!(status.success());
        let marker = fs::read_to_string(&out).unwrap();
        assert_eq!(!marker.is_empty(), kind == "edge", "{kind}: {marker:?}");
    }
}
/// An edge's record says which step its time went to; no other kind's does.
#[test]
fn an_edge_records_its_time_by_step() {
    let f = Fixture::new();
    // A process the sampler must name: a copy of `sleep` called `rustc`.
    let rustc = f.0.join("rustc");
    fs::copy("/usr/bin/sleep", &rustc).unwrap();
    for kind in ["edge", "lint"] {
        let status = f
            .command()
            .args(["--kind", kind, "--", "sh", "-c"])
            .arg(format!("'{}' 0.6; sleep 0.3", rustc.display()))
            .status()
            .unwrap();
        assert!(status.success());
    }
    let log = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let row = |kind: &str| {
        log.lines()
            .find(|l| l.contains(&format!("\"kind\":\"{kind}\"")))
            .unwrap()
            .to_owned()
    };
    assert!(!row("lint").contains("steps_ms"));
    let edge = row("edge");
    let after = |text: &str, key: &str| -> u64 {
        let rest = &text[text.find(key).unwrap_or_else(|| panic!("{key} in {text}")) + key.len()..];
        rest.split(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap()
    };
    let steps = &edge[edge.find("\"steps_ms\":{").expect("steps")..];
    let steps = &steps[..steps.find('}').unwrap()];
    let (rustc, cargo) = (after(steps, "\"rustc\":"), after(steps, "\"cargo\":"));
    assert!(rustc >= 300 && cargo > 0, "{steps}");
    let elapsed = after(&edge, "\"elapsed_ms\":");
    assert!(elapsed.abs_diff(rustc + cargo) <= 50, "{steps} of {elapsed}");
}
#[test]
fn capacity_and_link_wait_does_not_consume_cpu() {
    let f = Fixture::new();
    let mut a = f.spawn("link", "a");
    f.wait("a");
    let mut b = f.spawn("link", "b");
    thread::sleep(Duration::from_millis(80));
    let mut c = f.spawn("compile", "c");
    f.wait("c");
    assert!(!f.0.join("b").exists());
    let mut d = f.spawn("compile", "d");
    thread::sleep(Duration::from_millis(80));
    assert!(!f.0.join("d").exists());
    f.release("c", &mut c);
    f.wait("d");
    f.release("d", &mut d);
    f.release("a", &mut a);
    f.wait("b");
    f.release("b", &mut b);
}
#[test]
fn supervisor_death_does_not_release_live_child() {
    let f = Fixture::new();
    let mut a = f.spawn("compile", "a");
    f.wait("a");
    let mut b = f.spawn("compile", "b");
    f.wait("b");
    a.kill().unwrap();
    a.wait().unwrap();
    let mut c = f.spawn("compile", "c");
    thread::sleep(Duration::from_millis(150));
    assert!(!f.0.join("c").exists());
    fs::write(f.0.join("release-a"), "").unwrap();
    f.wait("c");
    f.release("c", &mut c);
    f.release("b", &mut b);
    let s = f.command().arg("--status").output().unwrap();
    assert!(String::from_utf8(s.stdout).unwrap().contains("\"jobs\":[]"));
}
#[test]
fn propagates_failure_and_signals() {
    let f = Fixture::new();
    for (body, want) in [("exit 42", 42), ("kill -TERM $$", 143)] {
        let s = f
            .command()
            .args(["--kind", "compile", "--", "sh", "-c", body])
            .status()
            .unwrap();
        assert_eq!(s.code(), Some(want));
    }
}
#[test]
fn priority_chooses_interactive_over_older_background() {
    let f = Fixture::new();
    let mut a = f.spawn("compile", "a");
    let mut b = f.spawn("compile", "b");
    f.wait("a");
    f.wait("b");
    let mut bg = f
        .command()
        .env("VIBEOS_JOB_CLASS", "background")
        .args([
            "--kind",
            "compile",
            "--",
            "sh",
            "-c",
            &format!("echo bg >> '{}'; sleep .2", f.0.join("order").display()),
        ])
        .spawn()
        .unwrap();
    thread::sleep(Duration::from_millis(100));
    let mut fg = f
        .command()
        .env("VIBEOS_JOB_CLASS", "interactive")
        .args([
            "--kind",
            "compile",
            "--",
            "sh",
            "-c",
            &format!("echo fg >> '{}'; sleep .2", f.0.join("order").display()),
        ])
        .spawn()
        .unwrap();
    thread::sleep(Duration::from_millis(100));
    f.release("a", &mut a);
    assert!(fg.wait().unwrap().success());
    assert!(bg.wait().unwrap().success());
    assert_eq!(fs::read_to_string(f.0.join("order")).unwrap(), "fg\nbg\n");
    f.release("b", &mut b);
}

#[test]
fn cache_guardian_survives_supervisor_and_does_not_leak_into_daemon() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new();
    let wrapper = f.0.join("cache-wrapper");
    fs::write(
        &wrapper,
        "#!/bin/sh\nsleep 2 >/dev/null 2>&1 &\nexec \"$@\"\n",
    )
    .unwrap();
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).unwrap();
    let body = format!(
        "touch '{}'; while test ! -f '{}'; do sleep .02; done",
        f.0.join("cached").display(),
        f.0.join("release-cached").display()
    );
    let mut cached = f
        .command()
        .env("VIBEOS_INNER_RUSTC_WRAPPER", &wrapper)
        .args(["sh", "-c", &body])
        .spawn()
        .unwrap();
    f.wait("cached");
    let mut other = f.spawn("compile", "other");
    f.wait("other");
    cached.kill().unwrap();
    cached.wait().unwrap();
    let mut waiting = f.spawn("compile", "waiting");
    thread::sleep(Duration::from_millis(100));
    assert!(!f.0.join("waiting").exists());
    fs::write(f.0.join("release-cached"), "").unwrap();
    f.wait("waiting"); // cache's detached sleep is still alive: it owns no lease.
    f.release("waiting", &mut waiting);
    f.release("other", &mut other);
    let result = f.command().arg("--status").output().unwrap();
    assert!(String::from_utf8(result.stdout)
        .unwrap()
        .contains("\"jobs\":[]"));
}

/// `--cpus N` as `class` on an 8-slot host, until `release-<name>` appears.
fn spawn_class(f: &Fixture, class: &str, kind: &str, cpus: &str, name: &str) -> Child {
    spawn_class_mib(f, class, kind, cpus, "4", name)
}

/// `spawn_class` asking for `mib` of a 128 MiB budget.
fn spawn_class_mib(f: &Fixture, class: &str, kind: &str, cpus: &str, mib: &str, name: &str) -> Child {
    f.command()
        .env("VIBEOS_HOST_MEMORY_MIB", "128")
        .env("VIBEOS_HOST_JOB_MEMORY_MIB", mib)
        .env("VIBEOS_HOST_JOB_SLOTS", "8")
        .env("VIBEOS_HOST_JOB_AGED_MS", "1500")
        .env("VIBEOS_JOB_CLASS", class)
        .args(["--kind", kind, "--cpus", cpus, "--", "sh", "-c"])
        .arg(format!(
            "echo $VIBEOS_HOST_JOB_CPUS > '{0}.width'; touch '{0}'; while test ! -f '{1}'; do sleep .02; done",
            f.0.join(name).display(),
            f.0.join(format!("release-{name}")).display()
        ))
        .spawn()
        .unwrap()
}

/// The floor left to lanes is for a lane job that starts on it. A slot kept for one that does
/// not, whatever stops it, is only an idle slot, and the gate's own small jobs waited for it.
#[test]
fn a_slot_no_waiting_lane_starts_on_goes_to_the_gate() {
    for (kind, cpus, why) in [("lint", "2", "too wide"), ("link", "1", "the link cap is taken")] {
        let f = Fixture::new();
        // One job may hold at most half the slots, so seven take two. The link slot is one of
        // them: the fixture allows one link.
        let mut gate = spawn_class(&f, "integration", "lint", "4", "gate");
        let mut wide = spawn_class(&f, "integration", "lint", "2", "wide");
        let mut link = spawn_class(&f, "integration", "link", "1", "link");
        for name in ["gate", "wide", "link"] {
            f.wait(name);
        }
        let mut lane = spawn_class(&f, "interactive", kind, cpus, "lane");
        thread::sleep(Duration::from_millis(150));
        let mut more = spawn_class(&f, "integration", "compile", "1", "more");
        f.wait("more");
        assert!(!f.0.join("lane").exists(), "lane should wait: {why}");
        f.release("link", &mut link);
        f.release("wide", &mut wide);
        f.wait("lane");
        for (name, child) in [("gate", &mut gate), ("more", &mut more), ("lane", &mut lane)] {
            f.release(name, child);
        }
    }
}

/// A gate job the floor only narrows keeps its place in the race for memory: lane jobs behind it
/// take neither the memory it waits for, nor, once it could start, the memory it is about to use.
#[test]
fn a_gate_job_the_floor_narrows_does_not_lose_its_memory_to_lanes() {
    let f = Fixture::new();
    let mut wide = spawn_class(&f, "integration", "lint", "4", "wide");
    let mut hog = spawn_class_mib(&f, "integration", "lint", "1", "64", "hog");
    f.wait("wide");
    f.wait("hog");
    // Three slots are free, and the floor leaves one of them to a waiting lane.
    let mut gate = spawn_class_mib(&f, "integration", "lint", "2-4", "96", "gate");
    thread::sleep(Duration::from_millis(150));
    let mut lanes: Vec<Child> = (0..3)
        .map(|i| spawn_class_mib(&f, "interactive", "compile", "1", "40", &format!("l{i}")))
        .collect();
    let none_started = |when: &str| {
        thread::sleep(Duration::from_millis(400));
        for i in 0..3 {
            assert!(!f.0.join(format!("l{i}")).exists(), "l{i} took the gate's memory {when}");
        }
    };
    none_started("while it waited");
    // Now the gate fits, still narrowed (three of its four), and so would a lane in its place.
    f.release("hog", &mut hog);
    f.wait("gate");
    none_started("as it started");
    f.release("gate", &mut gate);
    for (i, lane) in lanes.iter_mut().enumerate() {
        f.wait(&format!("l{i}"));
        f.release(&format!("l{i}"), lane);
    }
    f.release("wide", &mut wide);
}

/// A wide lane job behind a gate that would fill every slot still gets its turn: once aged, it
/// takes the floor's slot, though more of the gate's jobs wait ahead of it.
#[test]
fn a_wide_lane_job_gets_the_floor_once_it_has_aged() {
    let f = Fixture::new();
    let mut gate: Vec<Child> =
        (0..8).map(|i| spawn_class(&f, "integration", "compile", "1", &format!("g{i}"))).collect();
    for i in 0..8 {
        f.wait(&format!("g{i}"));
    }
    let mut lane = spawn_class(&f, "interactive", "lint", "4", "lane");
    let mut more: Vec<Child> =
        (0..2).map(|i| spawn_class(&f, "integration", "compile", "1", &format!("m{i}"))).collect();
    thread::sleep(Duration::from_millis(200));
    // Too wide for one slot and not aged: the gate keeps going.
    f.release("g0", &mut gate[0]);
    let mut end = test_budget::fixed(Duration::from_secs(10));
    while !f.0.join("m0").exists() && !f.0.join("m1").exists() {
        end.check(|| "a gate job on the freed slot".into());
        thread::sleep(Duration::from_millis(10));
    }
    assert!(!f.0.join("lane").exists());
    thread::sleep(Duration::from_millis(1600));
    f.release("g1", &mut gate[1]);
    f.wait("lane");
    assert_eq!(fs::read_to_string(f.0.join("lane.width")).unwrap().trim(), "1", "narrowed");
    assert!(!(f.0.join("m0").exists() && f.0.join("m1").exists()), "the slot was the lane's");
    f.release("lane", &mut lane);
    for i in 2..8 {
        f.release(&format!("g{i}"), &mut gate[i]);
    }
    for (i, child) in more.iter_mut().enumerate() {
        f.wait(&format!("m{i}"));
        f.release(&format!("m{i}"), child);
    }
}

/// A gate that holds every slot still lets a waiting lane job in: the next slot to free goes to
/// the lane, though the gate's own ticket sorts first, and the gate gets the one after.
#[test]
fn a_gate_holding_every_slot_leaves_the_next_one_to_a_waiting_lane() {
    let f = Fixture::new();
    let spawn = |class: &str, name: &str| {
        f.command()
            .env("VIBEOS_HOST_JOB_SLOTS", "8")
            .env("VIBEOS_JOB_CLASS", class)
            .args(["--kind", "compile", "--", "sh", "-c"])
            .arg(format!(
                "touch '{}'; while test ! -f '{}'; do sleep .02; done",
                f.0.join(name).display(),
                f.0.join(format!("release-{name}")).display()
            ))
            .spawn()
            .unwrap()
    };
    // No lane is waiting: the gate takes all eight.
    let mut gate: Vec<Child> = (0..8)
        .map(|i| spawn("integration", &format!("g{i}")))
        .collect();
    for i in 0..8 {
        f.wait(&format!("g{i}"));
    }
    let mut more = spawn("integration", "more");
    let mut lane = spawn("interactive", "lane");
    let mut end = test_budget::fixed(Duration::from_secs(10));
    loop {
        let out = f.command().arg("--status").output().unwrap();
        let s = String::from_utf8(out.stdout).unwrap();
        if s.matches("\"state\":\"waiting\"").count() == 2 {
            break;
        }
        end.check(|| format!("two waiting tickets: {s}"));
        thread::sleep(Duration::from_millis(10));
    }
    f.release("g0", &mut gate[0]);
    f.wait("lane");
    assert!(!f.0.join("more").exists(), "the gate took the lane's slot");
    f.release("g1", &mut gate[1]);
    f.wait("more");
    f.release("lane", &mut lane);
    f.release("more", &mut more);
    for (i, g) in gate.iter_mut().enumerate().skip(2) {
        f.release(&format!("g{i}"), g);
    }
}

/// A slot lock with no ticket behind it is named in --status with the process holding it.
#[test]
fn status_names_a_slot_held_without_a_ticket() {
    let f = Fixture::new();
    let status = || {
        let out = f.command().arg("--status").output().unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let mut a = f.spawn("compile", "a");
    f.wait("a");
    assert!(status().contains("\"foreign_slots\":[]"), "a ticketed slot");
    f.release("a", &mut a);
    let slot = fs::File::open(f.0.join("job-cpu-001")).unwrap();
    slot.lock().unwrap();
    let s = status();
    let want = format!(
        "\"foreign_slots\":[{{\"slot\":1,\"holders\":[{{\"pid\":{},",
        std::process::id()
    );
    assert!(s.contains(&want), "{s}");
    drop(slot);
    assert!(status().contains("\"foreign_slots\":[]"));
}

/// A command that is not itself a cache client can still start one (a cargo cell edge and a
/// `lint -- cargo build` both reach sccache through RUSTC_WRAPPER), and the server outlives
/// it. On 2026-12-18 nine of the host's 18 slots were locked by idle sccache servers.
#[test]
fn a_daemon_started_below_a_job_keeps_no_slot() {
    let f = Fixture::new();
    for kind in ["edge", "lint"] {
        let left = f
            .command()
            .args(["--kind", kind, "--", "sh", "-c"])
            .arg("sleep 60 >/dev/null 2>&1 &")
            .status()
            .unwrap();
        assert!(left.success());
    }
    // Both daemons are alive; both slots must still be grantable at once.
    let mut a = f.spawn("compile", "a");
    let mut b = f.spawn("compile", "b");
    f.wait("a");
    f.wait("b");
    f.release("a", &mut a);
    f.release("b", &mut b);
}

#[test]
fn respects_existing_legacy_lease_without_mutating_it() {
    use std::{fs::OpenOptions, os::fd::AsRawFd};
    unsafe extern "C" {
        fn flock(fd: i32, op: i32) -> i32;
    }
    let f = Fixture::new();
    let path = f.0.join("cpuheavy-00");
    fs::write(&path, "legacy-owner-metadata").unwrap();
    let lease = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .unwrap();
    assert_eq!(unsafe { flock(lease.as_raw_fd(), 2) }, 0);
    let mut first = f.spawn("compile", "first");
    f.wait("first");
    let mut second = f.spawn("compile", "second");
    thread::sleep(Duration::from_millis(100));
    assert!(!f.0.join("second").exists());
    assert_eq!(fs::read_to_string(&path).unwrap(), "legacy-owner-metadata");
    drop(lease);
    f.wait("second");
    f.release("first", &mut first);
    f.release("second", &mut second);
}

#[test]
fn smaller_limits_count_active_slots_above_the_new_prefix() {
    for kind in ["compile", "link"] {
        let f = Fixture::new();
        let spawn = |name: &str, smaller: bool| {
            let body = format!(
                "touch '{}'; while test ! -f '{}'; do sleep .02; done",
                f.0.join(name).display(),
                f.0.join(format!("release-{name}")).display()
            );
            let mut command = f.command();
            command.env("VIBEOS_HOST_LINK_SLOTS", if smaller { "1" } else { "2" });
            if smaller && kind == "compile" {
                command.env("VIBEOS_HOST_JOB_SLOTS", "1");
            }
            command
                .args(["--kind", kind, "--", "sh", "-c", &body])
                .spawn()
                .unwrap()
        };
        let mut low = spawn("low", false);
        f.wait("low");
        let mut high = spawn("high", false);
        f.wait("high");
        f.release("low", &mut low);
        let mut waiting = spawn("waiting", true);
        thread::sleep(Duration::from_millis(150));
        assert!(
            !f.0.join("waiting").exists(),
            "{kind} ignored higher active slot"
        );
        f.release("high", &mut high);
        f.wait("waiting");
        f.release("waiting", &mut waiting);
    }
}

#[test]
fn queued_compilers_fill_the_pool_and_report_run_ownership() {
    queued_compilers_with_registration_barrier(false);
}

#[test]
fn queued_compilers_waits_for_late_registrations() {
    queued_compilers_with_registration_barrier(true);
}

fn queued_compilers_with_registration_barrier(delayed: bool) {
    let f = Fixture::new();
    let registration_gate = f.0.join("register-late");
    let mut children = Vec::new();
    for n in 0..24 {
        let body = format!(
            "touch '{}'; while test ! -f '{}'; do sleep .02; done",
            f.0.join(format!("started-{n}")).display(),
            f.0.join("release-all").display()
        );
        // Hold two launchers before they enter the broker. Filling the active
        // pool cannot imply that every queued launcher has registered already.
        let mut command = if delayed && n >= 22 {
            let mut command = f.command_for("sh");
            command
                .args([
                    "-c",
                    "while test ! -f \"$1\"; do sleep .02; done; shift; exec \"$@\"",
                    "delayed-registration",
                ])
                .arg(&registration_gate)
                .arg(env!("CARGO_BIN_EXE_host-jobs"));
            command
        } else {
            f.command()
        };
        children.push(
            command
                .env("VIBEOS_HOST_JOB_SLOTS", "8")
                .env("VIBEOS_JOB_RUN", "/artifacts/exact-run")
                .env("VIBEOS_JOB_LAUNCHER_PID", "123")
                .args(["--kind", "compile", "--", "sh", "-c", &body])
                .spawn()
                .unwrap(),
        );
    }
    let count = || {
        fs::read_dir(&f.0)
            .unwrap()
            .filter(|p| {
                p.as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with("started-")
            })
            .count()
    };
    let mut end = test_budget::fixed(Duration::from_secs(10));
    while count() < 8 {
        end.check(|| "pool did not fill".into());
        thread::sleep(Duration::from_millis(10));
    }
    let mut registered_deadline = test_budget::fixed(Duration::from_secs(10));
    let status = loop {
        let result = f.command().arg("--status").output().unwrap();
        assert!(result.status.success(), "status query failed: {result:?}");
        let status = String::from_utf8(result.stdout).unwrap();
        let registered = status
            .matches("\"run_dir\":\"/artifacts/exact-run\"")
            .count();
        assert!(registered <= 24, "unexpected registrations: {status}");
        if delayed && registered == 22 {
            fs::write(&registration_gate, "").unwrap();
        }
        if registered == 24 {
            break status;
        }
        for child in &mut children {
            assert!(
                child.try_wait().unwrap().is_none(),
                "launcher exited before release-all"
            );
        }
        registered_deadline
            .check(|| format!("only {registered}/24 launchers registered: {status}"));
        thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(
        count(),
        8,
        "pool exceeded capacity while all admitted compilers were blocked at barrier"
    );
    assert_eq!(status.matches("\"state\":\"active\"").count(), 8);
    assert_eq!(
        status
            .matches("\"run_dir\":\"/artifacts/exact-run\"")
            .count(),
        24
    );
    assert_eq!(status.matches("\"launcher_pid\":\"123\"").count(), 24);
    fs::write(f.0.join("release-all"), "").unwrap();
    for child in &mut children {
        assert!(child.wait().unwrap().success());
    }
}

/// Reap a runner: its wait status, and the CPU time it and its children used. `None`: still
/// running, and `block` was false. Drop the `Child` next and never signal it: its pid is free.
fn reap(child: &Child, block: bool) -> Option<(i32, Duration)> {
    /// `struct rusage`: user and system time, then 14 counters.
    #[repr(C)]
    struct Usage {
        time: [[std::ffi::c_long; 2]; 2],
        _counters: [std::ffi::c_long; 14],
    }
    unsafe extern "C" {
        fn wait4(pid: i32, status: *mut i32, options: i32, usage: *mut Usage) -> i32;
    }
    const WNOHANG: i32 = 1;
    let mut status = 0;
    let mut used = Usage {
        time: [[0; 2]; 2],
        _counters: [0; 14],
    };
    let options = if block { 0 } else { WNOHANG };
    let got = unsafe { wait4(child.id() as i32, &mut status, options, &mut used) };
    assert!(got >= 0, "wait4: {}", std::io::Error::last_os_error());
    if got == 0 {
        return None;
    }
    let part = |[s, us]: [std::ffi::c_long; 2]| {
        Duration::from_secs(s as u64) + Duration::from_micros(us as u64)
    };
    Some((status, used.time.into_iter().map(part).sum()))
}

/// CPU one contended handoff may cost, in uncontended runner starts.
const HANDOFF_LIMIT: f64 = 30.0;

#[test]
fn more_than_128_waiters_work_with_low_file_descriptor_limit() {
    #[repr(C)]
    struct Limit {
        current: usize,
        maximum: usize,
    }
    unsafe extern "C" {
        fn setrlimit(resource: i32, limit: *const Limit) -> i32;
    }
    let f = Fixture::new();
    let mut blocker = f
        .command()
        .env("VIBEOS_HOST_JOB_SLOTS", "1")
        .args([
            "--kind",
            "compile",
            "--",
            "sh",
            "-c",
            &format!(
                "touch '{}'; while test ! -f '{}'; do sleep .02; done",
                f.0.join("blocker").display(),
                f.0.join("release-blocker").display()
            ),
        ])
        .spawn()
        .unwrap();
    f.wait("blocker");
    struct Waiters(Vec<Child>);
    impl Drop for Waiters {
        fn drop(&mut self) {
            for child in &mut self.0 {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
    let mut waiters = Waiters(Vec::new());
    for _ in 0..144 {
        let mut command = f.command();
        command
            .env("VIBEOS_HOST_JOB_SLOTS", "1")
            .args(["--kind", "compile", "--", "true"]);
        unsafe {
            command.pre_exec(|| {
                if setrlimit(
                    7,
                    &Limit {
                        current: 32,
                        maximum: 32,
                    },
                ) < 0
                {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        waiters.0.push(command.spawn().unwrap());
    }
    let mut end = test_budget::fixed(Duration::from_secs(20));
    loop {
        let registered = fs::read_dir(f.0.join("jobs")).unwrap().count();
        for child in &mut waiters.0 {
            assert!(
                child.try_wait().unwrap().is_none(),
                "queued runner exited before admission"
            );
        }
        if registered == 145 {
            break;
        }
        end.check(|| format!("only {registered}/145 runners registered"));
        thread::sleep(Duration::from_millis(20));
    }
    // The exact resource which broke cold fleet builds is absent entirely.
    for child in &waiters.0 {
        for fd in fs::read_dir(format!("/proc/{}/fd", child.id())).unwrap() {
            if let Ok(target) = fs::read_link(fd.unwrap().path()) {
                assert_ne!(target.to_string_lossy(), "anon_inode:inotify");
            }
        }
    }
    // Two bugs to catch. A convoy, where each handoff makes every waiter queue for the lock or
    // rescan the tickets, burns CPU, so it is judged by CPU time: a busy host stretches the
    // wall clock and hardly moves that. The unit is an uncontended start of the same runner.
    // Healthy is 6-12 units a handoff, since every handoff wakes every waiter; a broker that
    // rescanned the tickets on every wake cost 125-143.
    let solo = Fixture::new();
    let mut unit = Duration::ZERO;
    for _ in 0..48 {
        let child = solo
            .command()
            .env("VIBEOS_HOST_JOB_SLOTS", "1")
            .args(["--kind", "compile", "--", "true"])
            .spawn()
            .unwrap();
        let (status, cpu) = reap(&child, true).unwrap();
        assert_eq!(status, 0);
        unit += cpu;
    }
    unit /= 48;
    // A missed wake sleeps instead, and leaves each handoff to the 1 s timeout: 144 of them
    // take minutes. A healthy run takes 3-4 s, and 11 s sharing one core with three busy loops.
    let mut deadline = test_budget::fixed(Duration::from_secs(60));
    f.release("blocker", &mut blocker);
    let (mut spent, mut failed) = (Duration::ZERO, 0);
    while !waiters.0.is_empty() {
        waiters.0.retain(|child| match reap(child, false) {
            Some((status, cpu)) => {
                spent += cpu;
                failed += usize::from(status != 0);
                false
            }
            None => true,
        });
        assert_eq!(failed, 0, "queued runners failed");
        let finished = 144 - waiters.0.len();
        deadline.check(|| {
            format!("only {finished}/144 handoffs completed: a missed wake, or a convoy")
        });
        thread::sleep(Duration::from_millis(10));
    }
    let cost = spent.as_secs_f64() / 144.0 / unit.as_secs_f64();
    println!("a handoff cost {cost:.1} uncontended starts ({unit:?} of CPU each)");
    assert!(
        cost < HANDOFF_LIMIT,
        "admission convoy: a handoff cost {cost:.1} uncontended starts of CPU"
    );
}

#[test]
fn killed_unclaimed_grant_is_reclaimed_by_ticket_lock() {
    unsafe extern "C" {
        fn kill(pid: i32, signal: i32) -> i32;
    }
    let f = Fixture::new();
    let body = format!(
        "touch '{}'; while test ! -f '{}'; do sleep .02; done",
        f.0.join("blocker").display(),
        f.0.join("release-blocker").display()
    );
    let mut blocker = f
        .command()
        .env("VIBEOS_HOST_JOB_SLOTS", "1")
        .args(["--kind", "compile", "--", "sh", "-c", &body])
        .spawn()
        .unwrap();
    f.wait("blocker");
    let mut stopped = f
        .command()
        .env("VIBEOS_HOST_JOB_SLOTS", "1")
        .args(["--kind", "compile", "--", "true"])
        .spawn()
        .unwrap();
    let mut deadline = test_budget::fixed(Duration::from_secs(10));
    while fs::read_to_string(format!("/proc/{}/wchan", stopped.id())).unwrap_or_default()
        != "futex_do_wait"
    {
        deadline.check(|| "waiter never slept".into());
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(unsafe { kill(stopped.id() as i32, 19) }, 0); // stop only this test's sleeping waiter
    let mut next = f
        .command()
        .env("VIBEOS_HOST_JOB_SLOTS", "1")
        .args([
            "--kind",
            "compile",
            "--",
            "sh",
            "-c",
            &format!("touch '{}'", f.0.join("next").display()),
        ])
        .spawn()
        .unwrap();
    f.release("blocker", &mut blocker);
    let mut deadline = test_budget::fixed(Duration::from_secs(10));
    loop {
        let granted = fs::read_dir(f.0.join("jobs")).unwrap().any(|p| {
            let p = p.unwrap().path();
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with(&format!("-{}.json", stopped.id()))
                && fs::read_to_string(p)
                    .unwrap_or_default()
                    .contains("\"state\":\"granted\"")
        });
        if granted {
            break;
        }
        deadline.check(|| "stopped waiter was not granted its slot".into());
        thread::sleep(Duration::from_millis(10));
    }
    assert!(
        !f.0.join("next").exists(),
        "reserved slot was double-assigned"
    );
    stopped.kill().unwrap();
    stopped.wait().unwrap();
    f.wait("next");
    assert!(next.wait().unwrap().success());
}

#[test]
fn memory_waiters_leave_cpu_for_small_jobs_and_survive_owner_death() {
    let f = Fixture::new();
    let spawn = |name: &str, kind: &str, mib: &str| {
        f.command()
            .env("VIBEOS_HOST_MEMORY_MIB", "128")
            .env("VIBEOS_HOST_JOB_MEMORY_MIB", mib)
            .args([
                "--kind",
                kind,
                "--",
                "sh",
                "-c",
                &format!(
                    "touch '{}'; while test ! -f '{}'; do sleep .02; done",
                    f.0.join(name).display(),
                    f.0.join(format!("release-{name}")).display()
                ),
            ])
            .spawn()
            .unwrap()
    };
    let mut large = spawn("large", "compile", "96");
    f.wait("large");
    let mut lint = spawn("lint", "lint", "96");
    thread::sleep(Duration::from_millis(100));
    assert!(!f.0.join("lint").exists());
    let mut small = spawn("small", "compile", "16");
    f.wait("small");
    large.kill().unwrap();
    large.wait().unwrap();
    f.release("small", &mut small);
    thread::sleep(Duration::from_millis(150));
    assert!(
        !f.0.join("lint").exists(),
        "child must retain memory reservation"
    );
    fs::write(f.0.join("release-large"), "").unwrap();
    f.wait("lint");
    f.release("lint", &mut lint);
}

#[test]
fn an_oversize_head_drains_the_queue_runs_alone_then_backfill_resumes() {
    // 100 MiB free, budget 1024: 200 fits the budget but no idle host here.
    let f = Fixture::new();
    let spawn = |name: &str, mib: &str| {
        f.command()
            .env("VIBEOS_HOST_JOB_SLOTS", "4")
            .env("VIBEOS_HOST_MEMORY_AVAILABLE_MIB", "100")
            .env("VIBEOS_HOST_JOB_MEMORY_MIB", mib)
            .args([
                "--kind",
                "compile",
                "--",
                "sh",
                "-c",
                &format!(
                    "touch '{}'; while test ! -f '{}'; do sleep .02; done",
                    f.0.join(name).display(),
                    f.0.join(format!("release-{name}")).display()
                ),
            ])
            .spawn()
            .unwrap()
    };
    let mut running = spawn("running", "64");
    f.wait("running");
    let mut oversize = spawn("oversize", "200");
    thread::sleep(Duration::from_millis(150));
    // Queued behind the oversize head; it would fit beside `running`, but must not start.
    let mut small = spawn("small", "16");
    thread::sleep(Duration::from_millis(300));
    assert!(
        !f.0.join("oversize").exists(),
        "oversize waits for the running job"
    );
    assert!(
        !f.0.join("small").exists(),
        "nothing backfills past a draining head"
    );
    f.release("running", &mut running);
    f.wait("oversize");
    thread::sleep(Duration::from_millis(300));
    assert!(!f.0.join("small").exists(), "the oversize job runs alone");
    f.release("oversize", &mut oversize);
    f.wait("small");
    f.release("small", &mut small);
    let log = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let flagged: Vec<_> = log
        .lines()
        .filter(|l| l.contains("\"oversize\":true"))
        .collect();
    assert_eq!(
        flagged.len(),
        1,
        "only the oversize grant is flagged: {log}"
    );
    assert!(flagged[0].contains("\"oversize_ceiling_kib\":102400"));
}

#[test]
fn a_nested_ticket_runs_inside_its_parents_grant_and_never_waits_behind_the_head() {
    // The 2026-12-08 02:00 stall: a granted parent (a pytest) launches its own brokered
    // child and waits for it; an aged or oversize head that does not fit stops backfill;
    // the child queued FIFO behind that head, which waited on memory the parent held.
    let f = Fixture::new();
    let broker = env!("CARGO_BIN_EXE_host-jobs");
    let spawn = |mib: &str, script: String| {
        f.command()
            .env("VIBEOS_HOST_JOB_SLOTS", "4")
            .env("VIBEOS_HOST_MEMORY_AVAILABLE_MIB", "100")
            .env("VIBEOS_HOST_JOB_MEMORY_MIB", mib)
            .env("VIBEOS_JOB_CLASS", "integration")
            .args(["--kind", "lint", "--", "sh", "-c", &script])
            .spawn()
            .unwrap()
    };
    let p = |n: &str| f.0.join(n).display().to_string();
    // The parent strips VIBEOS_HOST_JOB_HELD, as test_artifact_dlltool does, so its child
    // takes a ticket of its own rather than the HELD pass-through.
    let mut parent = spawn(
        "64",
        format!(
            "touch '{}'; while test ! -f '{}'; do sleep .02; done; \
             env -u VIBEOS_HOST_JOB_HELD -u VIBEOS_JOB_CLASS {broker} --kind compile -- touch '{}'",
            p("parent"),
            p("go"),
            p("child")
        ),
    );
    f.wait("parent");
    let mut head = spawn("200", format!("touch '{}'", p("head")));
    thread::sleep(Duration::from_millis(200));
    fs::write(f.0.join("go"), "").unwrap();
    f.wait("child"); // before the fix: never, the child sat behind the draining head
    assert!(parent.wait().unwrap().success());
    f.wait("head");
    assert!(head.wait().unwrap().success());
    let log = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let child: Vec<_> = log
        .lines()
        .filter(|l| l.contains("\"nested_in\":"))
        .collect();
    assert_eq!(child.len(), 1, "{log}");
    // Nothing charged twice, and the child inherits the parent's (landing) class.
    assert!(child[0].contains("\"memory_kib\":0,"), "{}", child[0]);
    assert!(
        child[0].contains("\"job_class\":\"integration\""),
        "{}",
        child[0]
    );
}

#[test]
fn impossible_reservation_fails_before_command_and_metrics_preserve_exit() {
    let f = Fixture::new();
    let result = f
        .command()
        .env("VIBEOS_HOST_MEMORY_MIB", "16")
        .env("VIBEOS_HOST_JOB_MEMORY_MIB", "32")
        .args([
            "--kind",
            "lint",
            "--",
            "touch",
            f.0.join("unexpected").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(125));
    assert!(String::from_utf8(result.stderr)
        .unwrap()
        .contains("job requests"));
    assert!(!f.0.join("unexpected").exists());

    let result = f
        .command()
        .args([
            "--kind",
            "lint",
            "--",
            "python3",
            "-c",
            "x=bytearray(32*1024*1024); raise SystemExit(42)",
        ])
        .status()
        .unwrap();
    assert_eq!(result.code(), Some(42));
    let log = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    assert_eq!(log.lines().count(), 1);
    assert!(log.contains("\"exit\":42"));
    let peak: usize = log
        .split("\"wait4_maxrss_kib\":")
        .nth(1)
        .unwrap()
        .split(',')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        peak >= 32 * 1024,
        "kernel high-water measurement missed short allocation: {log}"
    );
    assert!(log.contains("\"kind\":\"lint\""));
}

#[test]
fn old_dispatcher_grant_is_rechecked_before_execution() {
    let f = Fixture::new();
    let mut a = f
        .command()
        .env("VIBEOS_HOST_MEMORY_MIB", "128")
        .env("VIBEOS_HOST_JOB_MEMORY_MIB", "96")
        .args([
            "--kind",
            "compile",
            "--",
            "sh",
            "-c",
            &format!(
                "touch '{}'; while test ! -f '{}'; do sleep .02; done",
                f.0.join("a").display(),
                f.0.join("release-a").display()
            ),
        ])
        .spawn()
        .unwrap();
    f.wait("a");
    let mut b = f
        .command()
        .env("VIBEOS_HOST_MEMORY_MIB", "128")
        .env("VIBEOS_HOST_JOB_MEMORY_MIB", "96")
        .args([
            "--kind",
            "lint",
            "--",
            "touch",
            f.0.join("b").to_str().unwrap(),
        ])
        .spawn()
        .unwrap();
    thread::sleep(Duration::from_millis(100));
    // Simulate an older broker granting the spare CPU without memory checks.
    use std::os::fd::AsRawFd;
    unsafe extern "C" {
        fn flock(fd: i32, op: i32) -> i32;
    }
    let mutex = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(f.0.join("jobs.lock"))
        .unwrap();
    assert_eq!(unsafe { flock(mutex.as_raw_fd(), 2) }, 0);
    let path = fs::read_dir(f.0.join("jobs"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.to_string_lossy()
                .ends_with(&format!("-lint-{}.json", b.id()))
        })
        .unwrap();
    let body = fs::read_to_string(&path).unwrap();
    assert!(body.contains("\"state\":\"waiting\""));
    fs::write(
        path,
        body.replace(
            "\"state\":\"waiting\"}",
            "\"state\":\"granted\",\"cpu_slot\":1}",
        ),
    )
    .unwrap();
    drop(mutex);
    thread::sleep(Duration::from_millis(1200));
    assert!(!f.0.join("b").exists());
    f.release("a", &mut a);
    assert!(b.wait().unwrap().success());
    assert!(f.0.join("b").exists());
}

#[test]
fn excessive_old_grants_do_not_deadlock_new_claimants() {
    let f = Fixture::new();
    // Hold both CPU slots while two memory-heavy jobs enqueue.
    let mut a = f.spawn("compile", "a");
    let mut b = f.spawn("compile", "b");
    f.wait("a");
    f.wait("b");
    let spawn = |name: &str| {
        f.command()
            .env("VIBEOS_HOST_MEMORY_MIB", "128")
            .env("VIBEOS_HOST_JOB_MEMORY_MIB", "96")
            .args([
                "--kind",
                "lint",
                "--",
                "sh",
                "-c",
                &format!(
                    "touch '{}'; while test ! -f '{}'; do sleep .02; done",
                    f.0.join(name).display(),
                    f.0.join(format!("release-{name}")).display()
                ),
            ])
            .spawn()
            .unwrap()
    };
    let mut c = spawn("c");
    let mut d = spawn("d");
    thread::sleep(Duration::from_millis(100));
    // Freeze claimants, release holders, and install two simultaneous old-style
    // grants whose total exceeds memory capacity. Neither is actually running.
    unsafe extern "C" {
        fn kill(pid: i32, signal: i32) -> i32;
        fn waitpid(pid: i32, status: *mut i32, options: i32) -> i32;
        fn flock(fd: i32, op: i32) -> i32;
    }
    use std::os::fd::AsRawFd;
    // Never stop a broker while it owns the queue mutex.
    let freeze_lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(f.0.join("jobs.lock"))
        .unwrap();
    assert_eq!(unsafe { flock(freeze_lock.as_raw_fd(), 2) }, 0);
    for child in [&c, &d] {
        assert_eq!(unsafe { kill(child.id() as i32, 19) }, 0);
        let mut status = 0;
        assert_eq!(
            unsafe { waitpid(child.id() as i32, &mut status, 2) },
            child.id() as i32
        );
        assert_eq!(status & 0xff, 0x7f);
    }
    drop(freeze_lock);
    f.release("a", &mut a);
    f.release("b", &mut b);
    let mutex = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(f.0.join("jobs.lock"))
        .unwrap();
    assert_eq!(unsafe { flock(mutex.as_raw_fd(), 2) }, 0);
    for (slot, child) in [&c, &d].iter().enumerate() {
        let path = fs::read_dir(f.0.join("jobs"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| {
                p.to_string_lossy()
                    .ends_with(&format!("-lint-{}.json", child.id()))
            })
            .unwrap();
        let mut body = fs::read_to_string(&path).unwrap();
        // A new dispatcher may already have granted one job after a holder exited.
        if body.contains("\"state\":\"waiting\"") {
            body = body.replace(
                "\"state\":\"waiting\"}",
                &format!("\"state\":\"granted\",\"cpu_slot\":{slot}}}"),
            );
        }
        fs::write(path, body).unwrap();
    }
    drop(mutex);
    // Resume C alone: it must start even though D has an excessive promise.
    assert_eq!(unsafe { kill(c.id() as i32, 18) }, 0);
    f.wait("c");
    assert_eq!(unsafe { kill(d.id() as i32, 18) }, 0);
    thread::sleep(Duration::from_millis(100));
    assert!(!f.0.join("d").exists());
    f.release("c", &mut c);
    f.wait("d");
    f.release("d", &mut d);
}

#[test]
fn fixture_process_guard() {
    if std::env::var("VIBEOS_HOST_JOBS_FIXTURE_GUARD").as_deref() != Ok("1") {
        return;
    }
    use std::io::Read;
    unsafe extern "C" {
        fn getpgrp() -> i32;
        fn kill(pid: i32, signal: i32) -> i32;
    }
    let pid = std::process::id() as i32;
    // Refuse to signal anything unless this process leads its own isolated group.
    assert!(pid > 1 && unsafe { getpgrp() } == pid);
    let mut byte = [0u8; 1];
    loop {
        match std::io::stdin().read(&mut byte) {
            Ok(0) => break,
            Ok(_) => continue,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => {
                eprintln!("fixture ownership pipe failed: {error}");
                break;
            }
        }
    }
    // Our unreaped guard PID pins this group identity; it cannot be recycled.
    unsafe {
        kill(-pid, 9);
    }
    std::process::exit(125);
}

#[test]
fn fixture_panic_closes_descendant_output_and_removes_its_directory() {
    use std::io::Read;
    use std::os::unix::process::ExitStatusExt;
    let f = Fixture::new();
    let path = f.0.clone();
    let mut child = f
        .command()
        .args([
            "--kind",
            "compile",
            "--",
            "sh",
            "-c",
            &format!(
                "echo owned-output; touch '{}'; while test ! -f '{}'; do sleep .02; done",
                f.0.join("ready").display(),
                f.0.join("never-released").display()
            ),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdout = child.stdout.take().unwrap();
    f.wait("ready");
    let (send, receive) = std::sync::mpsc::channel();
    let reader = thread::spawn(move || {
        let mut text = String::new();
        let result = stdout.read_to_string(&mut text).map(|_| text);
        let _ = send.send(result);
    });
    assert!(std::panic::catch_unwind(move || {
        let _owned = f;
        panic!("controlled assertion with a live barrier waiter");
    })
    .is_err());
    let text = receive
        .recv_timeout(Duration::from_secs(10))
        .expect("fixture descendants kept the captured output pipe open")
        .unwrap();
    assert_eq!(text, "owned-output\n");
    assert_eq!(child.wait().unwrap().signal(), Some(9));
    reader.join().unwrap();
    assert!(!path.exists());
}

#[test]
fn a_waiting_ticket_picks_up_a_profile_corrected_while_it_waits() {
    // 400 MiB free. `held` takes 64; `queued` has no profile yet, so it asks for the 512 MiB
    // compile floor and cannot start beside `held`. A profile written for it WHILE it waits
    // (what --forget-profile then a relearn does) must reach it without resubmission.
    let f = Fixture::new();
    let spawn = |name: &str, mib: Option<&str>| {
        let mut c = f.command();
        c.env("VIBEOS_HOST_JOB_SLOTS", "4")
            .env("VIBEOS_HOST_MEMORY_AVAILABLE_MIB", "400")
            .env("VIBEOS_HOST_JOB_REESTIMATE_MS", "50");
        match mib {
            Some(m) => c.env("VIBEOS_HOST_JOB_MEMORY_MIB", m),
            None => c.env_remove("VIBEOS_HOST_JOB_MEMORY_MIB"),
        };
        c.args([
            "--kind",
            "compile",
            "--",
            "sh",
            "-c",
            &format!(
                "touch '{}'; while test ! -f '{}'; do sleep .02; done",
                f.0.join(name).display(),
                f.0.join(format!("release-{name}")).display()
            ),
        ])
        .spawn()
        .unwrap()
    };
    let mut held = spawn("held", Some("64"));
    f.wait("held");
    let mut queued = spawn("queued", None);
    // Its ticket names the profile key it was estimated from.
    let mut end = test_budget::fixed(Duration::from_secs(10));
    let (ticket, key) = loop {
        let found = fs::read_dir(f.0.join("jobs"))
            .unwrap()
            .flatten()
            .find_map(|e| {
                let body = fs::read_to_string(e.path()).ok()?;
                if !body.contains("release-queued") {
                    return None;
                }
                let key = body
                    .split_once("\"profile\":\"")?
                    .1
                    .split('"')
                    .next()?
                    .to_owned();
                Some((e.path(), key))
            });
        if let Some(found) = found {
            break found;
        }
        end.check(|| "no ticket for `queued`".into());
        thread::sleep(Duration::from_millis(10));
    };
    assert!(fs::read_to_string(&ticket)
        .unwrap()
        .contains("\"memory_kib\":524288,"));
    thread::sleep(Duration::from_millis(300));
    assert!(
        !f.0.join("queued").exists(),
        "512 MiB does not fit beside 64 in 400"
    );
    let profiles = f.0.join("memory-profiles");
    fs::create_dir_all(&profiles).unwrap();
    fs::write(profiles.join(&key), "8192\n").unwrap();
    // Re-estimated: max(8 MiB x 1.25 + 64 MiB, the 256 MiB profiled minimum) = 256 MiB,
    // which fits beside `held` -- so it starts while `held` still runs.
    f.wait("queued");
    assert!(!f.0.join("release-held").exists());
    f.release("queued", &mut queued);
    f.release("held", &mut held);
    let log = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let row = log.lines().find(|l| l.contains("release-queued")).unwrap();
    assert!(row.contains("\"memory_kib\":262144,"), "{row}");
    assert_eq!(
        row.matches("\"profile\":").count(),
        1,
        "one profile field: {row}"
    );
}

#[test]
fn a_profiled_edge_reserves_its_profile_not_the_floor() {
    let f = Fixture::new();
    let run = || {
        let status = f
            .command()
            .env_remove("VIBEOS_HOST_JOB_MEMORY_MIB")
            .env("VIBEOS_HOST_MEMORY_MIB", "4096")
            .args(["--kind", "edge", "--", "cargo", "--version"])
            .status()
            .unwrap();
        assert!(status.success());
    };
    run();
    let log = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let first = log.lines().last().unwrap();
    assert!(first.contains("\"memory_kib\":2097152,"), "unprofiled: the floor: {first}");
    assert!(first.contains("\"profile_after_kib\":null"), "a hit starts no profile: {first}");
    let key = first.split("\"profile_key\":\"").nth(1).unwrap().split('"').next().unwrap();
    fs::create_dir_all(f.0.join("memory-profiles")).unwrap();
    fs::write(f.0.join("memory-profiles").join(key), "400000\n").unwrap();
    run();
    let log = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let second = log.lines().last().unwrap();
    assert!(
        second.contains(&format!("\"memory_kib\":{},", 400000 + 400000 / 4 + 64 * 1024)),
        "profiled: its compile peak: {second}"
    );
}

#[test]
fn a_lint_job_is_kept_long_term_with_its_profile_move_and_a_compile_is_not() {
    // 2026-12-10: a full-lint profile jumped to 13.9G and no job in job-metrics.jsonl (which
    // turns over in ~6 min) could say which tree's run wrote it.
    let f = Fixture::new();
    let run = |kind: &str| {
        let status = f
            .command()
            .args(["--kind", kind, "--", "python3", "-c", "x=bytearray(24*1024*1024)"])
            .status()
            .unwrap();
        assert!(status.success());
    };
    run("lint");
    run("compile");
    let main = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    assert_eq!(main.lines().count(), 2, "{main}");
    let kept = fs::read_to_string(f.0.join("job-metrics-kept.jsonl")).unwrap();
    let lines: Vec<&str> = kept.lines().collect();
    assert_eq!(lines.len(), 1, "only the lint job is kept: {kept}");
    assert!(lines[0].contains("\"kind\":\"lint\""), "{}", lines[0]);
    // Its first recording: no profile before, the learned one after, under its key.
    assert!(lines[0].contains("\"profile_before_kib\":null"), "{}", lines[0]);
    assert!(lines[0].contains("\"profile_key\":\""), "{}", lines[0]);
    let after: usize = lines[0]
        .split("\"profile_after_kib\":")
        .nth(1)
        .unwrap()
        .trim_end_matches(|c| c == '}' || c == '\n')
        .parse()
        .unwrap();
    assert!(after >= 24 * 1024, "the learned profile covers the 24 MiB peak: {after}");
}

/// `profiles::tool_identity` for a bare program name, resolved the same way.
fn identity_of(program: &str) -> String {
    use std::os::unix::fs::MetadataExt;
    let path = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|d| d.join(program))
        .find(|p| p.is_file())
        .unwrap();
    let m = fs::metadata(path).unwrap();
    format!("{}:{}:{}:{}.{}", m.dev(), m.ino(), m.size(), m.mtime(), m.mtime_nsec())
}

/// Batch 330 (2026-12-10) waited ~40 min to drain the fleet for a lint profile its own fix
/// had made stale. An oversize head whose profile came from another build of its tool is
/// re-estimated at the kind's default and starts beside running work; with the SAME build,
/// the profile is trusted and it keeps waiting. `patience` is how long it gets to start: a minute
/// where it must, as the host may be busy, and a moment where it must not.
fn oversize_head_with_tool(recorded: impl Fn() -> String, patience: u64) -> (bool, String) {
    let f = Fixture::new();
    let spawn = |name: &str, mib: Option<&str>| {
        let mut c = f.command();
        c.env("VIBEOS_HOST_JOB_SLOTS", "4")
            .env("VIBEOS_HOST_MEMORY_AVAILABLE_MIB", "700")
            .env("VIBEOS_HOST_JOB_REESTIMATE_MS", "50");
        match mib {
            Some(m) => c.env("VIBEOS_HOST_JOB_MEMORY_MIB", m),
            None => c.env_remove("VIBEOS_HOST_JOB_MEMORY_MIB"),
        };
        c.args([
            "--kind",
            "compile",
            "--",
            "sh",
            "-c",
            &format!(
                "touch '{}'; while test ! -f '{}'; do sleep .02; done",
                f.0.join(name).display(),
                f.0.join(format!("release-{name}")).display()
            ),
        ])
        .spawn()
        .unwrap()
    };
    // The key `queued` will have, learned from its first run (default estimate, fits).
    let mut probe = spawn("queued", None);
    f.wait("queued");
    f.release("queued", &mut probe);
    let log = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let key = log
        .lines()
        .find(|l| l.contains("release-queued"))
        .and_then(|l| l.split_once("\"profile_key\":\"")?.1.split('"').next().map(str::to_owned))
        .unwrap();
    for name in ["queued", "release-queued"] {
        fs::remove_file(f.0.join(name)).unwrap();
    }
    // Now a learned 640 MiB peak: 640 x 1.25 + 64 = 864 MiB, within the fixture's 1024 MiB
    // budget (over it, submission refuses outright) but over the ~700 an idle host has, so
    // an oversize head. The compile default (512) beside `held` (64) fits in 700.
    let profiles = f.0.join("memory-profiles");
    fs::write(profiles.join(&key), format!("{}\n", 640 * 1024)).unwrap();
    fs::write(profiles.join(".tool").join(&key), recorded()).unwrap();
    let mut held = spawn("held", Some("64"));
    f.wait("held");
    let mut queued = spawn("queued", None);
    let started = {
        let mut end = test_budget::fixed(Duration::from_secs(patience));
        loop {
            if f.0.join("queued").exists() {
                break true;
            }
            if !end.within() {
                break false;
            }
            thread::sleep(Duration::from_millis(20));
        }
    };
    let held_running = !f.0.join("release-held").exists();
    f.release("held", &mut held);
    f.wait("queued");
    f.release("queued", &mut queued);
    let log = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let row = log.lines().filter(|l| l.contains("release-queued")).last().unwrap().to_owned();
    (started && held_running, row)
}

#[test]
fn an_oversize_head_whose_tool_changed_is_reestimated_and_does_not_drain() {
    let (beside, row) = oversize_head_with_tool(|| "0:0:0:0.0".into(), 60);
    assert!(beside, "a stale profile must not make it wait for `held` to finish");
    assert!(row.contains("\"stale_profile_kib\":"), "{row}");
    assert!(row.contains("\"memory_kib\":524288,"), "the compile default: {row}");
}

#[test]
fn an_oversize_head_with_the_same_tool_keeps_its_profile_and_waits() {
    let (beside, row) = oversize_head_with_tool(|| identity_of("sh"), 3);
    assert!(!beside, "a profile from this very build is trusted: it waits for the drain");
    assert!(!row.contains("stale_profile_kib"), "{row}");
}

/// A cargo cell edge ticket (`--kind edge`) under saturation: more edges than CPU slots, each
/// running brokered children the way cargo runs build.rs, the body executor and rustc. The
/// children pass through on the edge's grant (VIBEOS_HOST_JOB_HELD), so an edge never waits
/// on a ticket of its own child: no deadlock however many edges hold the slots. The edges
/// themselves are metered: never more running than there are slots.
#[test]
fn edges_saturating_every_slot_finish_with_children_on_their_grant() {
    let f = Fixture::new();
    let broker = env!("CARGO_BIN_EXE_host-jobs");
    let edges: Vec<Child> = (0..6)
        .map(|n| {
            f.command()
                .args(["--kind", "edge", "--", "sh", "-c"])
                .arg(format!(
                    "{broker} --kind compile -- sleep .2 && {broker} --kind link -- sleep .2 \
                     && touch '{}'",
                    f.0.join(format!("edge-{n}")).display()
                ))
                .spawn()
                .unwrap()
        })
        .collect();
    let mut end = test_budget::fixed(Duration::from_secs(60));
    for (n, mut e) in edges.into_iter().enumerate() {
        loop {
            if let Some(status) = e.try_wait().unwrap() {
                assert!(status.success(), "edge {n}: {status}");
                break;
            }
            end.check(|| format!("edge {n} never finished: a deadlock"));
            thread::sleep(Duration::from_millis(20));
        }
        assert!(f.0.join(format!("edge-{n}")).exists());
    }
    let log = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let rows: Vec<&str> = log.lines().collect();
    assert!(
        rows.iter().all(|r| r.contains("\"kind\":\"edge\"")),
        "children took tickets of their own instead of the edge's grant:\n{log}"
    );
    assert_eq!(rows.len(), 6, "{log}");
    let field = |r: &str, k: &str| -> u64 {
        r.split(&format!("\"{k}\":"))
            .nth(1)
            .and_then(|t| t.split(|c: char| !c.is_ascii_digit()).next())
            .and_then(|t| t.parse().ok())
            .unwrap_or_else(|| panic!("{k} missing: {r}"))
    };
    let spans: Vec<(u64, u64)> = rows
        .iter()
        .map(|r| {
            let start = field(r, "created_ms") + field(r, "queue_ms");
            (start, start + field(r, "elapsed_ms"))
        })
        .collect();
    let most = spans
        .iter()
        .map(|(s, _)| spans.iter().filter(|(a, b)| a <= s && s < b).count())
        .max()
        .unwrap();
    assert!(most <= 2, "{most} edges ran at once on 2 slots: {spans:?}");
}

/// VIBEOS_EDGE_TICKETS=0: an edge runs its command directly, and a child takes its own ticket.
#[test]
fn the_edge_off_switch_runs_the_edge_unbrokered() {
    let f = Fixture::new();
    let broker = env!("CARGO_BIN_EXE_host-jobs");
    let status = f
        .command()
        .env("VIBEOS_EDGE_TICKETS", "0")
        .args(["--kind", "edge", "--", "sh", "-c"])
        .arg(format!("{broker} --kind compile -- true"))
        .status()
        .unwrap();
    assert!(status.success());
    let log = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    assert!(!log.contains("\"kind\":\"edge\""), "{log}");
    assert_eq!(log.matches("\"kind\":\"compile\"").count(), 1, "{log}");
}

/// The jobserver token: parents holding EVERY CPU slot each launch children that take their
/// own (nested) tickets, as a pytest stripping VIBEOS_HOST_JOB_HELD does. Before lending, a
/// nested child needed a free slot while its parent held one and waited on it: with every
/// slot so held, nothing ran again. Now a parent's first running child borrows its slot.
#[test]
fn a_nested_child_borrows_its_parents_slot_when_parents_hold_every_slot() {
    let f = Fixture::new();
    let broker = env!("CARGO_BIN_EXE_host-jobs");
    let parents: Vec<Child> = (0..4)
        .map(|n| {
            f.command()
                .args(["--kind", "compile", "--", "sh", "-c"])
                .arg(format!(
                    "env -u VIBEOS_HOST_JOB_HELD {broker} --kind compile -- sleep .2 && \
                     env -u VIBEOS_HOST_JOB_HELD {broker} --kind compile -- sleep .2 && \
                     touch '{}'",
                    f.0.join(format!("parent-{n}")).display()
                ))
                .spawn()
                .unwrap()
        })
        .collect();
    let mut end = test_budget::fixed(Duration::from_secs(60));
    for (n, mut p) in parents.into_iter().enumerate() {
        loop {
            if let Some(status) = p.try_wait().unwrap() {
                assert!(status.success(), "parent {n}: {status}");
                break;
            }
            end.check(|| format!("parent {n} never finished: a deadlock"));
            thread::sleep(Duration::from_millis(20));
        }
    }
    let log = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let children: Vec<&str> = log.lines().filter(|l| l.contains("\"nested_in\":")).collect();
    assert_eq!(children.len(), 8, "{log}");
    assert!(
        children.iter().all(|c| c.contains("\"cpu_lent_by\":")),
        "every child ran on its waiting parent's slot:\n{log}"
    );
}

/// A `--cpus <cpus> --grow` lint of `class` on an 8-slot host, until `release-<name>` appears.
/// Its shell writes the width it started at and the ticket it is given to `<name>.width`.
fn spawn_growing(f: &Fixture, class: &str, cpus: &str, name: &str) -> Child {
    growing(f, class, cpus, name).spawn().unwrap()
}
fn growing(f: &Fixture, class: &str, cpus: &str, name: &str) -> Command {
    let mut command = f.command();
    command
        .env("VIBEOS_HOST_JOB_SLOTS", "8")
        .env("VIBEOS_JOB_CLASS", class)
        .args(["--kind", "lint", "--cpus", cpus, "--grow", "--", "sh", "-c"])
        .arg(format!(
            "echo \"$VIBEOS_HOST_JOB_CPUS ${{VIBEOS_HOST_JOB_TICKET:-none}}\" > '{0}.width'; touch '{0}'; \
             while test ! -f '{1}'; do sleep .02; done",
            f.0.join(name).display(),
            f.0.join(format!("release-{name}")).display()
        ));
    command
}
/// The width a growing job started at, and the ticket it reads its width from.
fn growing_ticket(f: &Fixture, name: &str) -> (String, PathBuf) {
    let line = fs::read_to_string(f.0.join(format!("{name}.width"))).unwrap();
    let (width, ticket) = line.trim().split_once(' ').unwrap();
    (width.into(), ticket.into())
}
/// The number at the start of `key`'s value, or of its list.
fn field(body: &str, key: &str) -> Option<usize> {
    let value = body.split_once(&format!("\"{key}\":"))?.1.trim_start_matches('[');
    value.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}
/// None too while the ticket is half written: it is rewritten in place.
fn ticket_field(ticket: &PathBuf, key: &str) -> Option<usize> {
    let body = fs::read_to_string(ticket).ok()?;
    body.ends_with('}').then(|| field(&body, key))?
}
fn wait_weight(ticket: &PathBuf, want: usize) {
    let mut end = test_budget::fixed(Duration::from_secs(20));
    while ticket_field(ticket, "cpu_weight") != Some(want) {
        end.check(|| format!("weight {want}: {:?}", fs::read_to_string(ticket)));
        thread::sleep(Duration::from_millis(20));
    }
}
/// Until `want` jobs are running or waiting.
fn wait_tickets(f: &Fixture, want: usize) {
    let mut end = test_budget::fixed(Duration::from_secs(20));
    let count = || {
        let dir = fs::read_dir(f.0.join("jobs")).unwrap();
        dir.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).count()
    };
    while count() < want {
        end.check(|| format!("{want} tickets, not {}", count()));
        thread::sleep(Duration::from_millis(10));
    }
}
/// Which of the 8 slot files somebody holds, whatever the tickets say.
fn locked_slots(f: &Fixture) -> Vec<usize> {
    unsafe extern "C" {
        fn flock(fd: i32, op: i32) -> i32;
    }
    use std::os::fd::AsRawFd;
    (0..8)
        .filter(|i| {
            fs::File::open(f.0.join(format!("job-cpu-{i:03}")))
                .is_ok_and(|file| unsafe { flock(file.as_raw_fd(), 2 | 4) } != 0)
        })
        .collect()
}

/// A narrowed job takes slots that free up while it runs: every second one while others wait, all
/// of them once nobody does. Its ticket never names a slot it has not locked.
#[test]
fn a_narrowed_job_grows_by_every_second_slot_then_by_those_nobody_waits_for() {
    let f = Fixture::new();
    let mut others: Vec<Child> =
        (0..7).map(|i| spawn_class(&f, "interactive", "compile", "1", &format!("o{i}"))).collect();
    for i in 0..7 {
        f.wait(&format!("o{i}"));
    }
    let mut lint = spawn_growing(&f, "interactive", "1-4", "lint");
    f.wait("lint");
    let (width, ticket) = growing_ticket(&f, "lint");
    assert_eq!(width, "1");
    // Two jobs wait: the first slot that frees is theirs, the second the lint's, the third theirs.
    let mut next: Vec<Child> = Vec::new();
    for i in 0..2 {
        next.push(spawn_class(&f, "interactive", "compile", "1", &format!("n{i}")));
        wait_tickets(&f, 9 + i);
    }
    f.release("o0", &mut others[0]);
    f.wait("n0");
    assert_eq!(ticket_field(&ticket, "cpu_weight"), Some(1), "the first went to a waiting job");
    f.release("o1", &mut others[1]);
    wait_weight(&ticket, 2);
    assert!(!f.0.join("n1").exists(), "the second is the lint's turn");
    f.release("o2", &mut others[2]);
    f.wait("n1");
    assert_eq!(ticket_field(&ticket, "cpu_weight"), Some(2), "never two in a row while one waits");
    // Nobody waits for these four; it asked for four in all.
    for i in 3..7 {
        f.release(&format!("o{i}"), &mut others[i]);
    }
    wait_weight(&ticket, 4);
    let body = fs::read_to_string(&ticket).unwrap();
    let slots = body.split_once("\"cpu_slots\":[").unwrap().1.split_once(']').unwrap().0;
    let slots: Vec<usize> = slots.split(',').map(|s| s.parse().unwrap()).collect();
    let locked = locked_slots(&f);
    assert_eq!(slots.len(), 4);
    assert!(slots.iter().all(|slot| locked.contains(slot)), "{slots:?} of {locked:?}");
    assert_eq!(locked.len(), 6, "its four and the two that waited: {locked:?}");
    f.release("lint", &mut lint);
    f.release("n0", &mut next[0]);
    f.release("n1", &mut next[1]);
    assert_eq!(locked_slots(&f), Vec::<usize>::new());
    let metrics = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let line = metrics.lines().find(|l| l.contains("cpu_grown_from")).expect("the run's record");
    assert_eq!((field(line, "cpu_grown_from"), field(line, "cpu_weight")), (Some(1), Some(4)));
}

/// A command that says it can use fewer slots keeps only those it started on and those it named:
/// a waiting job gets the rest while it runs. It may ask for them again.
#[test]
fn a_grown_job_gives_back_the_slots_its_command_cannot_use() {
    let f = Fixture::new();
    let mut others: Vec<Child> =
        (0..7).map(|i| spawn_class(&f, "interactive", "compile", "1", &format!("o{i}"))).collect();
    for i in 0..7 {
        f.wait(&format!("o{i}"));
    }
    let mut lint = spawn_growing(&f, "interactive", "1-4", "lint");
    f.wait("lint");
    let (width, ticket) = growing_ticket(&f, "lint");
    assert_eq!(width, "1");
    let uses = ticket.with_extension("uses");
    fs::write(&uses, "2").unwrap();
    for i in 0..3 {
        f.release(&format!("o{i}"), &mut others[i]);
    }
    wait_weight(&ticket, 2);
    // Two slots are free and it asked for four, but after another job came and went it has two.
    let mut small = spawn_class(&f, "interactive", "compile", "1", "small");
    f.wait("small");
    f.release("small", &mut small);
    assert_eq!(ticket_field(&ticket, "cpu_weight"), Some(2), "never more than it can use");
    fs::write(&uses, "4").unwrap();
    wait_weight(&ticket, 4);
    let mut waiting = spawn_class(&f, "interactive", "compile", "1", "waiting");
    wait_tickets(&f, 6);
    assert!(!f.0.join("waiting").exists(), "every slot is held");
    fs::write(&uses, "0").unwrap();
    f.wait("waiting");
    wait_weight(&ticket, 1);
    let locked = locked_slots(&f);
    assert_eq!(locked.len(), 6, "its first slot and the five other jobs': {locked:?}");
    let own = ticket_field(&ticket, "cpu_slot").unwrap();
    assert!(locked.contains(&own), "{own} of {locked:?}");
    // It has work again: the two free slots at once, the fourth when a job ends. Until then its
    // command runs on: giving slots back never makes it wait for them.
    fs::write(&uses, "4").unwrap();
    wait_weight(&ticket, 3);
    f.release("waiting", &mut waiting);
    wait_weight(&ticket, 4);
    assert_eq!(locked_slots(&f).len(), 8);
    f.release("lint", &mut lint);
    for i in 3..7 {
        f.release(&format!("o{i}"), &mut others[i]);
    }
    assert_eq!(locked_slots(&f), Vec::<usize>::new());
    assert!(!uses.exists());
    let metrics = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let line = metrics.lines().find(|l| l.contains("cpu_grown_from")).expect("the run's record");
    let of = |key| field(line, key);
    assert_eq!((of("cpu_grown_from"), of("cpu_widest"), of("cpu_weight")), (Some(1), Some(4), Some(4)));
    let (held, elapsed) = (of("cpu_slot_ms").unwrap(), of("elapsed_ms").unwrap());
    assert!(held > elapsed && held < 4 * elapsed, "{held} slot ms in {elapsed} ms");
}

/// Two builds whose steps always wait must not starve a growing job (2026-12-25: 485 s on one
/// slot): it reaches its width while the queue is never empty, and the queue gets at least as many
/// slots as it does.
#[test]
fn a_growing_job_reaches_its_width_beside_a_queue_that_never_empties() {
    let f = Fixture::new();
    let mut running: Vec<(String, Child)> = Vec::new();
    for i in 0..7 {
        running.push((format!("q{i}"), spawn_class(&f, "interactive", "compile", "1", &format!("q{i}"))));
    }
    for i in 0..7 {
        f.wait(&format!("q{i}"));
    }
    let mut lint = spawn_growing(&f, "interactive", "1-4", "lint");
    f.wait("lint");
    let (width, ticket) = growing_ticket(&f, "lint");
    assert_eq!(width, "1");
    for i in 7..20 {
        running.push((format!("q{i}"), spawn_class(&f, "interactive", "compile", "1", &format!("q{i}"))));
        wait_tickets(&f, i + 2);
    }
    // Release a running one at a time; each slot goes to the next in the queue or to the lint.
    let (mut queue, mut width) = (0, 1);
    for freed in 0..6 {
        let at = running.iter().position(|(n, _)| f.0.join(n).exists()).unwrap();
        let (name, mut child) = running.remove(at);
        f.release(&name, &mut child);
        let mut end = test_budget::fixed(Duration::from_secs(20));
        loop {
            let started = (7..20).filter(|i| f.0.join(format!("q{i}")).exists()).count();
            let now = ticket_field(&ticket, "cpu_weight").unwrap_or(width);
            if started + now > queue + width {
                (queue, width) = (started, now);
                break;
            }
            end.check(|| format!("slot {freed} went to nobody: queue {started}, lint {now}"));
            thread::sleep(Duration::from_millis(10));
        }
        assert!(queue >= width - 1, "the queue had {queue} slots, the lint {}", width - 1);
    }
    assert_eq!((queue, width), (3, 4), "every second slot, up to its width");
    for (name, _) in &running {
        fs::write(f.0.join(format!("release-{name}")), "").unwrap();
    }
    for (_, child) in &mut running {
        assert!(child.wait().unwrap().success());
    }
    f.release("lint", &mut lint);
}

/// A job that needs several slots at once gathers them as before, beside a growing job whose turn
/// it is, and starts on its full width.
#[test]
fn a_wide_job_still_gathers_its_slots_beside_a_growing_one() {
    let f = Fixture::new();
    // Not `spawn_class`: any job may dispatch, and those let a ticket age in 1.5 s.
    let mut others: Vec<Child> =
        (0..7).map(|i| spawn_growing(&f, "interactive", "1", &format!("o{i}"))).collect();
    for i in 0..7 {
        f.wait(&format!("o{i}"));
    }
    let mut lint = spawn_growing(&f, "interactive", "1-4", "lint");
    f.wait("lint");
    let (_, ticket) = growing_ticket(&f, "lint");
    let mut small = spawn_growing(&f, "interactive", "1", "small");
    wait_tickets(&f, 9);
    let mut wide = spawn_growing(&f, "interactive", "4", "wide");
    wait_tickets(&f, 10);
    let mut late = spawn_growing(&f, "interactive", "1", "late");
    wait_tickets(&f, 11);
    f.release("o0", &mut others[0]);
    f.wait("small"); // The lint has a turn now.
    for i in 1..5 {
        assert!(!f.0.join("wide").exists(), "{} slots are not four", i - 1);
        f.release(&format!("o{i}"), &mut others[i]);
        if i < 4 {
            thread::sleep(Duration::from_millis(300));
            assert_eq!(ticket_field(&ticket, "cpu_weight"), Some(1), "slot {i} is the wide job's");
        }
    }
    f.wait("wide");
    assert_eq!(growing_ticket(&f, "wide").0, "4", "all its slots at once");
    assert_eq!(ticket_field(&ticket, "cpu_weight"), Some(1));
    // And then the turn is the lint's, ahead of the small job that still waits.
    f.release("o5", &mut others[5]);
    wait_weight(&ticket, 2);
    assert!(!f.0.join("late").exists());
    f.release("wide", &mut wide);
    f.wait("late");
    f.release("o6", &mut others[6]);
    f.release("small", &mut small);
    f.release("late", &mut late);
    f.release("lint", &mut lint);
}

/// `count` one-slot jobs of each of `lanes` lanes, each running `.1 s` and then the next: builds
/// whose steps always wait. Stops when `stop` appears; `<lane>.steps` has a line per step.
fn spawn_builds(f: &Fixture, lanes: usize, count: usize) -> Vec<Child> {
    let broker = env!("CARGO_BIN_EXE_host-jobs");
    let mut out = Vec::new();
    for lane in 0..lanes {
        for _ in 0..count {
            // In the fixture's process group: a failed test ends them too.
            let mut c = f.command_for("sh");
            c.env("VIBEOS_HOST_JOB_SLOTS", "18")
                .env("CLAUDE_CODE_SESSION_ID", format!("build-{lane}"))
                .arg("-c")
                .arg(format!(
                    "while test ! -f '{0}'; do {broker} --kind compile -- \
                     sh -c 'date +%s%N >> {1}; sleep .1' || exit 1; done",
                    f.0.join("stop").display(),
                    f.0.join(format!("build-{lane}.steps")).display()
                ));
            out.push(c.spawn().unwrap());
        }
    }
    out
}
fn steps(f: &Fixture, lane: usize) -> usize {
    fs::read_to_string(f.0.join(format!("build-{lane}.steps"))).unwrap_or_default().lines().count()
}
/// Until every one of `lanes` builds has started `more` further steps.
fn wait_steps(f: &Fixture, lanes: usize, more: usize) {
    let from: Vec<usize> = (0..lanes).map(|l| steps(f, l)).collect();
    let mut end = test_budget::fixed(Duration::from_secs(20));
    while (0..lanes).any(|l| steps(f, l) < from[l] + more) {
        end.check(|| {
            let now: Vec<usize> = (0..lanes).map(|l| steps(f, l) - from[l]).collect();
            format!("steps started since: {now:?}")
        });
        thread::sleep(Duration::from_millis(20));
    }
}
fn lane_job(f: &Fixture, lane: &str, cpus: &str, name: &str) -> Child {
    growing(f, "interactive", cpus, name)
        .env("VIBEOS_HOST_JOB_SLOTS", "18")
        .env("CLAUDE_CODE_SESSION_ID", lane)
        .spawn()
        .unwrap()
}
fn end_builds(f: &Fixture, builds: &mut [Child]) {
    fs::write(f.0.join("stop"), "").unwrap();
    for b in builds {
        assert!(b.wait().unwrap().success());
    }
}

/// 2026-12-25: one lane's checks held 16 of 18 slots and nine builds stood still for 299 s. With
/// builds waiting, a second wide job of the same lane does not start, a growing one stays within
/// the lane's part, and every build goes on.
#[test]
fn one_lane_with_two_growing_jobs_leaves_every_other_lane_its_part() {
    let f = Fixture::new();
    // Two sessions' worth of names, one lane: its first job runs wide before anybody waits.
    let mut first = lane_job(&f, "checks", "2-8", "first");
    f.wait("first");
    assert_eq!(growing_ticket(&f, "first").0, "8", "alone it takes all it asks for");
    // Nine lanes with three steps each, which end when this test says so: some of them wait all
    // the time. Builds of short steps had moments without a waiting one on a loaded host, in
    // which the second job rightly took the slots nobody wanted (2026-12-26).
    let mut steps: Vec<(usize, String, Child)> = (0..27)
        .map(|i| {
            let name = format!("step{i}");
            let child = lane_job(&f, &format!("build-{}", i % 9), "1", &name);
            (i % 9, name, child)
        })
        .collect();
    wait_tickets(&f, 28);
    let started = |f: &Fixture| (0..27).filter(|i| f.0.join(format!("step{i}")).exists()).count();
    let wait_started = |f: &Fixture, count: usize| {
        let mut end = test_budget::fixed(Duration::from_secs(20));
        while started(f) < count {
            end.check(|| format!("{} steps started, not {count}", started(f)));
            thread::sleep(Duration::from_millis(10));
        }
    };
    // Ends a running step, of a lane with the most left so that all nine stay, and sees its slot
    // go to a waiting one.
    let hand_on = |f: &Fixture, steps: &mut Vec<(usize, String, Child)>| {
        let count = started(f);
        let left = |lane: usize| steps.iter().filter(|s| s.0 == lane).count();
        let at = (0..steps.len())
            .filter(|i| f.0.join(&steps[*i].1).exists())
            .max_by_key(|i| left(steps[*i].0))
            .unwrap();
        let (_, name, mut child) = steps.remove(at);
        f.release(&name, &mut child);
        wait_started(f, count + 1);
    };
    wait_started(&f, 10);
    let mut second = lane_job(&f, "checks", "2-8", "second");
    wait_tickets(&f, 29);
    for _ in 0..3 {
        hand_on(&f, &mut steps);
        assert!(!f.0.join("second").exists(), "the lane holds 8 of 18, four times its part");
    }
    f.release("first", &mut first);
    f.wait("second");
    let (width, ticket) = growing_ticket(&f, "second");
    assert_eq!(width, "2", "its part of 18 slots for ten lanes");
    wait_started(&f, 13 + 6);
    for _ in 0..6 {
        hand_on(&f, &mut steps);
        assert_eq!(ticket_field(&ticket, "cpu_weight"), Some(2), "no turn beyond its part while builds wait");
    }
    assert_eq!(started(&f), 25, "two steps still wait");
    for (_, name, _) in &steps {
        fs::write(f.0.join(format!("release-{name}")), "").unwrap();
    }
    for (_, _, child) in &mut steps {
        assert!(child.wait().unwrap().success());
    }
    wait_weight(&ticket, 8);
    f.release("second", &mut second);
}

/// Nine lanes leave two slots each, and a job that needs eight at once still runs, on eight, if
/// its lane holds nothing.
#[test]
fn a_fixed_wide_job_starts_beside_nine_busy_lanes() {
    let f = Fixture::new();
    let mut builds = spawn_builds(&f, 9, 3);
    wait_steps(&f, 9, 2);
    let mut wide = lane_job(&f, "checks", "8", "wide");
    f.wait("wide");
    assert_eq!(growing_ticket(&f, "wide").0, "8");
    wait_steps(&f, 9, 5);
    f.release("wide", &mut wide);
    end_builds(&f, &mut builds);
}

/// The next slot goes to a lane that holds none, not to an older job of a lane that runs one.
#[test]
fn a_lane_that_holds_nothing_goes_before_an_older_job_of_one_that_does() {
    let f = Fixture::new();
    let job = |lane: &str, cpus: &str, name: &str| {
        growing(&f, "interactive", cpus, name)
            .env("VIBEOS_HOST_JOB_SLOTS", "4")
            .env("CLAUDE_CODE_SESSION_ID", lane)
            .spawn()
            .unwrap()
    };
    let mut running = [job("a", "1", "a1"), job("c", "2", "c1"), job("d", "1", "d1")];
    for name in ["a1", "c1", "d1"] {
        f.wait(name);
    }
    let mut older = job("a", "1", "a2");
    wait_tickets(&f, 4);
    let mut idle = job("b", "1", "b1");
    wait_tickets(&f, 5);
    // Every slot is taken: that is what both wait for, though a's lane also has its part.
    let last = || fs::read_to_string(f.0.join("dispatch-last.json")).unwrap_or_default();
    let mut end = test_budget::fixed(Duration::from_secs(20));
    while !last().contains("\"cpus_full\":2") {
        end.check(|| format!("the reasons are wrong: {}", last()));
        thread::sleep(Duration::from_millis(10));
    }
    f.release("d1", &mut running[2]); // Four slots for a, b and c: a may have a second one.
    f.wait("b1");
    assert!(!f.0.join("a2").exists());
    f.release("b1", &mut idle);
    f.wait("a2");
    f.release("a2", &mut older);
    f.release("a1", &mut running[0]);
    f.release("c1", &mut running[1]);
}

/// A gate's job takes a free slot even when it would be a growing lane job's turn, and the lanes'
/// share beside the gate still has room for it.
#[test]
fn a_growing_lane_job_has_no_turn_before_the_gate() {
    let f = Fixture::new();
    let mut gates: Vec<Child> =
        (0..5).map(|i| spawn_class(&f, "integration", "compile", "1", &format!("g{i}"))).collect();
    let mut lanes: Vec<Child> =
        (0..2).map(|i| spawn_class(&f, "interactive", "compile", "1", &format!("l{i}"))).collect();
    for name in ["g0", "g1", "g2", "g3", "g4", "l0", "l1"] {
        f.wait(name);
    }
    let mut lint = spawn_growing(&f, "interactive", "1-4", "lint");
    f.wait("lint");
    let (_, ticket) = growing_ticket(&f, "lint");
    let mut small = spawn_class(&f, "interactive", "compile", "1", "small");
    wait_tickets(&f, 9);
    f.release("g0", &mut gates[0]);
    f.wait("small"); // Lanes hold four of eight, their most, and the lint has a turn.
    let mut next = spawn_class(&f, "integration", "compile", "1", "next");
    wait_tickets(&f, 9);
    f.release("l0", &mut lanes[0]);
    f.wait("next");
    assert_eq!(ticket_field(&ticket, "cpu_weight"), Some(1));
    // The next one is the lint's: no gate job waits.
    f.release("g1", &mut gates[1]);
    wait_weight(&ticket, 2);
    f.release("next", &mut next);
    f.release("small", &mut small);
    f.release("l1", &mut lanes[1]);
    for i in 2..5 {
        f.release(&format!("g{i}"), &mut gates[i]);
    }
    f.release("lint", &mut lint);
}

/// A job that starts narrow reserves, from the start, for the width it may grow to: the peak of
/// its command's wide runs, which narrow runs (and an older broker's record of them) leave alone.
#[test]
fn a_narrow_start_reserves_for_the_wide_run_it_may_become() {
    let f = Fixture::new();
    let mut lint = spawn_growing(&f, "interactive", "1-4", "lint");
    f.wait("lint");
    assert_eq!(growing_ticket(&f, "lint"), ("4".into(), "none".into()), "alone: full width");
    f.release("lint", &mut lint);
    let log = fs::read_to_string(f.0.join("job-metrics.jsonl")).unwrap();
    let key = log.split("\"profile_key\":\"").nth(1).unwrap().split('"').next().unwrap();
    let profiles = f.0.join("memory-profiles");
    let wide = profiles.join(".wide").join(key);
    let line = fs::read_to_string(&wide).unwrap();
    let [_, width, at, later] = line.trim().split(' ').collect::<Vec<_>>()[..] else {
        panic!("{line}")
    };
    assert_eq!((width, later), ("4", "0"), "{line}");
    fs::write(&wide, format!("400000 4 {at} 0\n")).unwrap();
    fs::write(profiles.join(key), "1000\n").unwrap();
    for name in ["lint", "release-lint", "lint.width"] {
        fs::remove_file(f.0.join(name)).unwrap();
    }

    // Not `spawn_class`: any job may dispatch, by its own budget, and those have 128 MiB.
    let mut others: Vec<Child> =
        (0..7).map(|i| spawn_growing(&f, "interactive", "1", &format!("o{i}"))).collect();
    for i in 0..7 {
        f.wait(&format!("o{i}"));
    }
    // By its profile now, not the fixture's fixed estimate.
    let mut lint = growing(&f, "interactive", "1-4", "lint")
        .env_remove("VIBEOS_HOST_JOB_MEMORY_MIB")
        .spawn()
        .unwrap();
    f.wait("lint");
    let (width, ticket) = growing_ticket(&f, "lint");
    assert_eq!(width, "1");
    let reserved = 400000 + 400000 / 4 + 64 * 1024;
    assert_eq!(ticket_field(&ticket, "memory_kib"), Some(reserved));
    for (i, other) in others.iter_mut().enumerate() {
        f.release(&format!("o{i}"), other);
    }
    wait_weight(&ticket, 4);
    assert_eq!(ticket_field(&ticket, "memory_kib"), Some(reserved), "grown, on the same reservation");
    f.release("lint", &mut lint);
    let after = fs::read_to_string(&wide).unwrap();
    assert!(after.contains(&format!("400000 4 {at} 0\n")), "a grown run ages nothing: {after}");
}

/// Beside a gate a lane job grows only as far as a new lane job could start: not into the reserve.
#[test]
fn a_lane_job_does_not_grow_into_the_landing_reserve() {
    let f = Fixture::new();
    let mut gate = spawn_class(&f, "integration", "compile", "1", "gate");
    let mut lanes: Vec<Child> =
        (0..3).map(|i| spawn_class(&f, "interactive", "compile", "1", &format!("l{i}"))).collect();
    f.wait("gate");
    for i in 0..3 {
        f.wait(&format!("l{i}"));
    }
    let mut lint = spawn_growing(&f, "interactive", "1-4", "lint");
    f.wait("lint");
    let (width, ticket) = growing_ticket(&f, "lint");
    assert_eq!(width, "1", "lanes hold four of eight, their most beside a gate");
    thread::sleep(Duration::from_millis(2500));
    assert_eq!(ticket_field(&ticket, "cpu_weight"), Some(1), "three slots free, all reserved");
    f.release("l0", &mut lanes[0]);
    wait_weight(&ticket, 2);
    thread::sleep(Duration::from_millis(1500));
    assert_eq!(ticket_field(&ticket, "cpu_weight"), Some(2), "one lane slot came free");
    f.release("gate", &mut gate);
    wait_weight(&ticket, 4);
    for i in 1..3 {
        f.release(&format!("l{i}"), &mut lanes[i]);
    }
    f.release("lint", &mut lint);
}

/// Killed at any moment, a grown job leaves nothing behind: its guardian holds every slot, so the
/// first pass after its death finds them all free and its ticket gone.
#[test]
fn a_grown_job_killed_gives_every_slot_back() {
    unsafe extern "C" {
        fn kill(pid: i32, signal: i32) -> i32;
    }
    // Spread over a growth step (one a second), so some kills land before it and some after.
    for delay in [0, 300, 900, 1000, 1100, 1700] {
        let f = Fixture::new();
        let mut other = spawn_class(&f, "interactive", "lint", "4", "other");
        let mut fill = spawn_class(&f, "interactive", "lint", "3", "fill");
        f.wait("other");
        f.wait("fill");
        let mut lint = spawn_growing(&f, "interactive", "1-4", "lint");
        f.wait("lint");
        let (width, ticket) = growing_ticket(&f, "lint");
        assert_eq!(width, "1");
        f.release("other", &mut other);
        thread::sleep(Duration::from_millis(delay));
        let guardian = loop {
            if let Some(pid) = ticket_field(&ticket, "guardian_pid") {
                break pid as i32;
            }
        };
        assert_eq!(unsafe { kill(guardian, 9) }, 0);
        let _ = lint.wait();
        // Four slots only a dead lint could still hold, beside `fill`'s three.
        let mut after = spawn_class(&f, "interactive", "lint", "4", "after");
        f.wait("after");
        assert_eq!(locked_slots(&f).len(), 7, "killed after {delay} ms");
        assert!(!ticket.exists(), "killed after {delay} ms");
        fs::write(f.0.join("release-lint"), "").unwrap();
        f.release("after", &mut after);
        f.release("fill", &mut fill);
    }
}

/// A job that got its full width, or never asked to grow, is told of no ticket to follow.
#[test]
fn only_a_narrowed_growing_job_is_given_its_ticket() {
    let f = Fixture::new();
    let mut full = spawn_growing(&f, "interactive", "4", "full");
    f.wait("full");
    let line = fs::read_to_string(f.0.join("full.width")).unwrap();
    assert_eq!(line.trim(), "4 none");
    f.release("full", &mut full);
}
