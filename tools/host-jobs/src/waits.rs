//! Why each ticket waited, and what a wide ticket's hold cost, in milliseconds.
//!
//! `queue_ms` says how long a job queued, not what for: a lint that waited 14 minutes for
//! memory and one that waited for CPU slots left the same record. Each dispatch pass knows, so
//! it charges the time since the previous pass to the reason that pass gave each ticket. The
//! running totals live in `<root>/wait-reasons`, under the queue mutex, not in the tickets: a
//! waiting ticket is rewritten by its owner (`reestimate`), which would lose them. A grant
//! carries its totals into the ticket, and so into job-metrics.jsonl.
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::Path,
};

/// CPU slots a wide ticket keeps idle this pass (`holds_slots`), and how many of them the
/// tickets behind it would have started on.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Hold {
    pub slots: u64,
    pub wanted: u64,
}

#[derive(Default, Debug, PartialEq)]
struct Entry {
    reason: String,
    since: u64,
    hold: Hold,
    held_ms: u64,
    held_slot_ms: u64,
    wanted_slot_ms: u64,
    by_reason: BTreeMap<String, u64>,
}

impl Entry {
    /// Charge the time since the last pass to what that pass decided.
    fn charge(&mut self, now: u64) {
        let ms = now.saturating_sub(self.since);
        self.since = self.since.max(now);
        if ms == 0 {
            return;
        }
        *self.by_reason.entry(self.reason.clone()).or_default() += ms;
        if self.hold.slots > 0 {
            self.held_ms += ms;
            self.held_slot_ms += ms * self.hold.slots;
            self.wanted_slot_ms += ms * self.hold.wanted;
        }
    }
    fn line(&self, ticket: &str) -> String {
        let reasons: Vec<String> =
            self.by_reason.iter().map(|(k, v)| format!("{k}={v}")).collect();
        format!(
            "{ticket} {} {} {} {} {} {} {} {}\n",
            self.reason,
            self.since,
            self.hold.slots,
            self.hold.wanted,
            self.held_ms,
            self.held_slot_ms,
            self.wanted_slot_ms,
            reasons.join(",")
        )
    }
    fn parse(line: &str) -> Option<(String, Self)> {
        let mut f = line.split(' ');
        let ticket = f.next()?.to_string();
        let reason = f.next()?.to_string();
        let mut n = || f.next()?.parse::<u64>().ok();
        let since = n()?;
        let hold = Hold { slots: n()?, wanted: n()? };
        let (held_ms, held_slot_ms, wanted_slot_ms) = (n()?, n()?, n()?);
        let by_reason = f
            .next()?
            .split(',')
            .filter(|kv| !kv.is_empty())
            .map(|kv| {
                let (k, v) = kv.split_once('=')?;
                Some((k.to_string(), v.parse().ok()?))
            })
            .collect::<Option<_>>()?;
        Some((ticket, Self { reason, since, hold, held_ms, held_slot_ms, wanted_slot_ms, by_reason }))
    }
}

pub struct Waits {
    now: u64,
    old: HashMap<String, Entry>,
    new: BTreeMap<String, Entry>,
}

impl Waits {
    /// The totals as of `now`. A line that does not parse is dropped: that ticket's record
    /// restarts, and no job waits on its own bookkeeping.
    pub fn load(root: &Path, now: u64) -> Self {
        let text = fs::read_to_string(root.join("wait-reasons")).unwrap_or_default();
        Self { now, old: text.lines().filter_map(Entry::parse).collect(), new: BTreeMap::new() }
    }
    /// This pass left `ticket` in state `reason`; from here until the next pass, that is what
    /// it waits for. `born` starts the clock of a ticket no pass has seen.
    pub fn set(&mut self, ticket: &str, born: u64, reason: &str) {
        let mut e = self.new.remove(ticket).or_else(|| self.old.remove(ticket)).unwrap_or_else(|| {
            Entry { reason: "before_first_pass".into(), since: born, ..Entry::default() }
        });
        e.charge(self.now);
        e.reason = reason.into();
        e.hold = Hold::default();
        self.new.insert(ticket.into(), e);
    }
    /// `ticket` keeps slots idle from this pass until the next.
    pub fn hold(&mut self, ticket: &str, hold: Hold) {
        if let Some(e) = self.new.get_mut(ticket) {
            e.hold = hold;
        }
    }
    /// The fields a grant carries: `"wait_ms":{..}`, and the cost of its holds if it had any.
    pub fn fields(&self, ticket: &str) -> String {
        let Some(e) = self.new.get(ticket) else {
            return String::new();
        };
        let reasons: Vec<String> =
            e.by_reason.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();
        let mut out = format!(",\"wait_ms\":{{{}}}", reasons.join(","));
        if e.held_ms > 0 {
            out.push_str(&format!(
                ",\"held_ms\":{},\"held_slot_ms\":{},\"held_wanted_slot_ms\":{}",
                e.held_ms, e.held_slot_ms, e.wanted_slot_ms
            ));
        }
        out
    }
    /// Keep only the tickets this pass saw. A failed write loses telemetry, never a dispatch.
    pub fn save(&self, root: &Path) {
        let text: String = self.new.iter().map(|(k, e)| e.line(k)).collect();
        let tmp = root.join(format!("wait-reasons.{}", std::process::id()));
        if fs::write(&tmp, text).is_ok() {
            let _ = fs::rename(&tmp, root.join("wait-reasons"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_is_charged_to_the_reason_the_last_pass_gave_and_holds_to_their_holder() {
        let dir = std::env::temp_dir().join(format!("waits-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let pass = |now: u64, f: &dyn Fn(&mut Waits)| {
            let mut w = Waits::load(&dir, now);
            f(&mut w);
            w.save(&dir);
            w
        };
        pass(1_010, &|w| w.set("a", 1_000, "memory"));
        pass(1_110, &|w| {
            w.set("a", 1_000, "cpus_full");
            w.hold("a", Hold { slots: 3, wanted: 2 });
            w.set("gone", 1_100, "memory");
        });
        // The hold ends when a later pass does not renew it.
        pass(1_310, &|w| w.set("a", 1_000, "cpus_full"));
        let w = pass(1_350, &|w| w.set("a", 1_000, "granted"));
        assert_eq!(
            w.fields("a"),
            ",\"wait_ms\":{\"before_first_pass\":10,\"cpus_full\":240,\"memory\":100},\
             \"held_ms\":200,\"held_slot_ms\":600,\"held_wanted_slot_ms\":400"
        );
        assert_eq!(w.fields("gone"), "", "a ticket that left the queue is forgotten");
        // A clock that steps back charges nothing, and a torn file starts over.
        pass(1_300, &|w| w.set("a", 1_000, "granted"));
        fs::write(dir.join("wait-reasons"), "a memory 13").unwrap();
        let w = pass(1_400, &|w| w.set("a", 1_390, "memory"));
        assert_eq!(w.fields("a"), ",\"wait_ms\":{\"before_first_pass\":10}");
        fs::remove_dir_all(&dir).unwrap();
    }
}
