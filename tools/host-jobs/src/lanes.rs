//! How many CPU slots one lane may hold while others wait.
//!
//! A lane is a session, not a worktree: one session's two worktrees share one part. On
//! 2026-12-25 one lane's `check` and `check-tooling` held 16 of 18 slots, and no build of eight
//! other lanes could start a job for 299 s. The reserve and the floor only sit between the gate
//! and the lanes, and by age alone one lane's early tickets come before everybody's later ones.
//!
//! So while another lane waits, a lane that holds its part of the slots goes last: it gets what
//! the others leave. A lane that holds nothing may start one job of any width, or a job that
//! needs eight slots at once would never run beside nine lanes. Slots cannot be taken back, so
//! this bounds what a lane starts and not what it already runs.
use super::{is_landing, is_lent, is_nested, weight, Row};
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    path::PathBuf,
};

/// The lane this process works for: its session, else (Codex, a terminal) the topmost process it
/// descends from below init.
pub fn own() -> String {
    match env::var("CLAUDE_CODE_SESSION_ID") {
        Ok(id) if !id.is_empty() => id,
        _ => format!("pid-{}", topmost(std::process::id())),
    }
}

fn topmost(mut pid: u32) -> u32 {
    while let Some(parent) = parent(pid).filter(|p| *p > 1) {
        pid = parent;
    }
    pid
}

fn parent(pid: u32) -> Option<u32> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse().ok()
}

/// The lane on a ticket. An older broker's has none: its worktree stands in.
pub fn of(body: &str) -> &str {
    ["lane", "repo", "cwd"].iter().find_map(|key| text(body, key)).unwrap_or("")
}

fn text<'a>(body: &'a str, key: &str) -> Option<&'a str> {
    let value = body.split_once(&format!("\"{key}\":\""))?.1.split('"').next()?;
    (!value.is_empty()).then_some(value)
}

/// The oldest waiting ticket of each lane that holds nothing: it goes ahead of every other lane
/// ticket. Known-short jobs go first otherwise, and beside builds full of them a lane whose
/// steps were not learned yet got no slot for 20 s. Background work and nested jobs stay put.
pub fn first_of_idle(rows: &[Row]) -> HashSet<PathBuf> {
    let waiting = |r: &&Row| r.4.contains("\"state\":\"waiting\"");
    let busy: HashSet<&str> = rows.iter().filter(|r| !waiting(r)).map(|r| of(&r.4)).collect();
    let mut first: HashMap<&str, &Row> = HashMap::new();
    for r in rows.iter().filter(waiting) {
        let lane = of(&r.4);
        if busy.contains(lane) || is_landing(&r.4) || is_nested(&r.4) || r.2 > 1 {
            continue;
        }
        let oldest = first.entry(lane).or_insert(r);
        if (r.1, &r.0) < (oldest.1, &oldest.0) {
            *oldest = r;
        }
    }
    first.into_values().map(|r| r.0.clone()).collect()
}

#[derive(Default)]
struct Lane {
    held: usize,
    waiting: usize,
}

/// The lanes with a ticket now. A gate is none of them.
pub struct Lanes(HashMap<String, Lane>);

impl Lanes {
    pub fn of(rows: &[Row]) -> Self {
        let mut lanes: HashMap<String, Lane> = HashMap::new();
        for r in rows.iter().filter(|r| !is_landing(&r.4) && !is_lent(&r.4)) {
            let lane = lanes.entry(of(&r.4).into()).or_default();
            if r.4.contains("\"state\":\"waiting\"") {
                lane.waiting += 1;
            } else {
                lane.held += weight(&r.4);
            }
        }
        Self(lanes)
    }
    /// Slots `lane` may still take of `limit` less the gate's `reserve`, for a job of at least
    /// `min` slots; `None` when no other lane waits. Rounded up: the parts cover every slot.
    pub fn room(&self, lane: &str, limit: usize, reserve: usize, min: usize) -> Option<usize> {
        if !self.0.iter().any(|(name, l)| name != lane && l.waiting > 0) {
            return None;
        }
        let part = limit.saturating_sub(reserve).max(1).div_ceil(self.0.len().max(1));
        let held = self.0.get(lane).map_or(0, |l| l.held);
        Some(if held == 0 { part.max(min) } else { part.saturating_sub(held) })
    }
    pub fn started(&mut self, lane: &str, slots: usize) {
        let lane = self.0.entry(lane.into()).or_default();
        lane.held += slots;
        lane.waiting = lane.waiting.saturating_sub(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(lane: &str, weight: usize, state: &str, more: &str) -> Row {
        let body = format!(
            "{{\"cwd\":\"/w/{lane}\",\"repo\":\"\",\"lane\":\"{lane}\",\"cpu_weight\":{weight}{more},\"state\":\"{state}\"}}"
        );
        (Default::default(), 0, 0, "compile".into(), body)
    }

    #[test]
    fn a_lane_has_its_part_only_while_another_waits_and_one_job_of_any_width_at_first() {
        let gate = ",\"job_class\":\"integration\"";
        let mut rows = vec![row("a", 6, "active", ""), row("a", 1, "waiting", "")];
        rows.push(row("gate", 8, "waiting", gate));
        assert_eq!(Lanes::of(&rows).room("a", 18, 0, 1), None, "only a gate waits");
        rows.push(row("b", 8, "waiting", ""));
        rows.push(row("c", 1, "active", ""));
        let mut lanes = Lanes::of(&rows);
        assert_eq!(lanes.room("a", 18, 0, 1), Some(0), "18 for three lanes");
        assert_eq!(lanes.room("a", 20, 0, 1), Some(1), "20 for three is seven, not six");
        assert_eq!(lanes.room("c", 18, 0, 1), Some(5));
        assert_eq!(lanes.room("c", 18, 9, 1), Some(2), "nine are left beside a gate");
        assert_eq!(lanes.room("b", 18, 0, 8), Some(8), "it holds nothing yet");
        lanes.started("b", 8);
        assert_eq!(lanes.room("b", 18, 0, 8), Some(0));
        assert_eq!(lanes.room("c", 18, 0, 1), Some(5), "a still waits");
    }

    #[test]
    fn the_oldest_ticket_of_a_lane_that_holds_nothing_goes_first() {
        let at = |mut r: Row, name: &str, born: u64, rank: u8| {
            (r.0, r.1, r.2) = (name.into(), born, rank);
            r
        };
        let rows = [
            at(row("a", 1, "active", ""), "a0", 1, 1),
            at(row("a", 1, "waiting", ""), "a1", 2, 1),
            at(row("b", 1, "waiting", ""), "b1", 9, 1),
            at(row("b", 1, "waiting", ""), "b0", 5, 1),
            at(row("c", 1, "waiting", ""), "c0", 3, 2),
            at(row("d", 1, "waiting", ",\"job_class\":\"integration\""), "d0", 4, 0),
        ];
        assert_eq!(first_of_idle(&rows), HashSet::from(["b0".into()]));
    }

    #[test]
    fn a_ticket_without_a_lane_counts_by_its_worktree() {
        assert_eq!(of("{\"cwd\":\"/w/a/build\",\"repo\":\"/w/a\"}"), "/w/a");
        assert_eq!(of("{\"cwd\":\"/w/a\",\"repo\":\"\"}"), "/w/a");
        assert_eq!(topmost(1), 1);
        assert!(parent(std::process::id()).is_some());
    }
}
