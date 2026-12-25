//! Every process and thread of a hung amd64 guest, read through the QEMU monitor.
//!
//! `capture_cpu_state` shows only the threads ON a CPU. A guest whose one interesting thread
//! sleeps forever (the apitest sweeper that woke neither for its child's exit nor for its own
//! 120 s timeout, 20261221-165628-IwxiJy) looks idle there. This walks the kernel's own lists
//! and labels what separates the possible causes:
//!
//! * `SIGNALED-OBJECT`: Waiting, yet an object it waits on is signaled (a missed wake);
//! * `OVERDUE-TIMER`: Waiting with a timer still queued after its due time;
//! * `TIMER-GONE`: Waiting on its own timer, which is not queued and not signaled;
//! * `ON-NO-LIST`: Ready, Standby or DeferredReady but on no processor's lists (a lost thread).
//!
//! The labels are leads: the caller stops the VM around the walk, but a thread stopped halfway
//! through a transition can carry one, so believe a label only if the resample repeats it.
use std::collections::{BTreeMap, BTreeSet};

/// Offsets from sdk/lib/rust/ntkrnl-sys/src/bindgen_amd64.rs; `layout_matches_ksamd64` checks
/// the ones the assembler header also carries.
mod off {
    pub const SIGNAL_STATE: u64 = 0x4;
    pub const T_KERNEL_STACK: u64 = 0x38;
    pub const T_APC_PROCESS: u64 = 0x48 + 0x20;
    pub const T_NEXT_PROCESSOR: u64 = 0x74;
    pub const T_DEFERRED_PROCESSOR: u64 = 0x75;
    pub const T_WAIT_STATUS: u64 = 0x80;
    pub const T_WAIT_BLOCK_LIST: u64 = 0x88;
    pub const T_WAIT_REASON: u64 = 0x92;
    pub const T_SWAP_BUSY: u64 = 0x95;
    /// WaitListEntry, SwapListEntry: also the ready-list and deferred-ready link.
    pub const T_WAIT_LIST_ENTRY: u64 = 0x98;
    pub const T_TIMER: u64 = 0xb8;
    pub const T_PRIORITY: u64 = 0x93;
    pub const T_CONTEXT_SWITCHES: u64 = 0x124;
    pub const T_STATE: u64 = 0x154;
    pub const T_WAIT_TIME: u64 = 0x184;
    pub const T_STACK_RESIDENT: u64 = 0x1f4;
    pub const T_BASE_PRIORITY: u64 = 0x1f5;
    pub const T_PRIORITY_DECREMENT: u64 = 0x1f6;
    pub const T_AFFINITY: u64 = 0x208;
    pub const T_THREAD_LIST_ENTRY: u64 = 0x2d8;
    pub const T_CID_THREAD: u64 = 0x378 + 8;
    pub const TIMER_DUE: u64 = 0x18;
    pub const WB_OBJECT: u64 = 0x18;
    pub const WB_NEXT: u64 = 0x20;
    pub const P_THREAD_LIST: u64 = 0x70;
    pub const P_PID: u64 = 0xd0;
    pub const P_LINKS: u64 = 0xd8;
    pub const P_NAME: u64 = 0x260;
    /// KUSER_SHARED_DATA.TickCount, at its kernel address.
    pub const TICK_COUNT: u64 = 0xffff_f780_0000_0320;
    pub const PRCB_IN_KPCR: u64 = 0x180;
    pub const PRCB_CURRENT: u64 = 0x8;
    pub const PRCB_DEFERRED: u64 = 0xd88;
    pub const PRCB_READY_SUMMARY: u64 = 0x2818;
    pub const PRCB_READY_LISTS: u64 = 0x2820;
}
const THREAD_WORDS: usize = 0x388 / 8;
const PROCESS_OBJECT: u8 = 3;
const THREAD_OBJECT: u8 = 6;
const WAITING: u8 = 5;
const MAX_PROCESSES: usize = 256;
const MAX_THREADS: usize = 1024;

/// Reads `n` 64-bit words at a guest virtual address, or None.
pub type Reader<'a> = dyn FnMut(u64, usize) -> Option<Vec<u64>> + 'a;

fn kernel(a: u64) -> bool {
    a >= 0xffff_8000_0000_0000 && a % 8 == 0
}
/// The `size`-byte field at `at` of a structure read as words.
fn field(words: &[u64], at: u64, size: u32) -> u64 {
    let word = words.get((at / 8) as usize).copied().unwrap_or(0) >> ((at % 8) * 8);
    if size == 8 {
        word
    } else {
        word & ((1u64 << (size * 8)) - 1)
    }
}
fn state_name(state: u8) -> &'static str {
    match state {
        0 => "Initialized",
        1 => "Ready",
        2 => "Running",
        3 => "Standby",
        4 => "Terminated",
        5 => "Waiting",
        6 => "Transition",
        7 => "DeferredReady",
        8 => "GateWait",
        _ => "?",
    }
}
/// Follows a doubly linked list from `head`, returning the entries. Stops at the head, at an
/// unreadable link or after `cap`.
fn list(read: &mut Reader, head: u64, cap: usize) -> Vec<u64> {
    let mut out = Vec::new();
    let mut at = head;
    while out.len() < cap {
        let Some(next) = read(at, 1).and_then(|w| w.first().copied()) else {
            break;
        };
        if next == head || !kernel(next) || out.contains(&next) {
            break;
        }
        out.push(next);
        at = next;
    }
    out
}
struct Process {
    base: u64,
    pid: u64,
    name: String,
}
fn process(read: &mut Reader, base: u64) -> Option<Process> {
    if !kernel(base) || field(&read(base, 1)?, 0, 1) as u8 != PROCESS_OBJECT {
        return None; // PsActiveProcessHead sits in this ring too and is no process
    }
    let pid = *read(base + off::P_PID, 1)?.first()?;
    let name = read(base + off::P_NAME, 2)?
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .take_while(|&b| b != 0)
        .map(|b| if b.is_ascii_graphic() { b as char } else { '?' })
        .collect();
    Some(Process { base, pid, name })
}

/// The report. `kpcrs`: (cpu, KPCR address) of every CPU caught in kernel mode; `cpus` is how
/// many the guest has, so a missing one is said rather than read as "on no list".
pub fn report(read: &mut Reader, kpcrs: &[(u64, u64)], cpus: usize, now: Option<u64>) -> String {
    let ticks = read(off::TICK_COUNT, 1).map(|w| w[0] as u32);
    let mut lines = vec![format!(
        "=== guest threads (amd64) === TickCount={}",
        ticks.map_or("?".into(), |t| t.to_string())
    )];
    let mut queued: BTreeMap<u64, String> = BTreeMap::new();
    let mut seeds = Vec::new();
    for &(cpu, kpcr) in kpcrs {
        let prcb = kpcr + off::PRCB_IN_KPCR;
        let Some(heads) = read(prcb + off::PRCB_CURRENT, 3) else {
            lines.push(format!("processor {cpu}: PRCB 0x{prcb:x} unreadable"));
            continue;
        };
        let (current, next, idle) = (field(&heads, 0, 8), field(&heads, 8, 8), field(&heads, 16, 8));
        seeds.push(current);
        for (thread, what) in [(current, "current"), (next, "NextThread"), (idle, "idle")] {
            if thread != 0 {
                queued.entry(thread).or_insert(format!("cpu{cpu} {what}"));
            }
        }
        let mut deferred = Vec::new();
        let mut at = prcb + off::PRCB_DEFERRED;
        while deferred.len() < MAX_THREADS {
            let link = read(at, 1).and_then(|w| w.first().copied()).unwrap_or(0);
            if !kernel(link) || deferred.contains(&link) {
                break;
            }
            deferred.push(link);
            at = link;
        }
        for link in &deferred {
            queued
                .entry(link - off::T_WAIT_LIST_ENTRY)
                .or_insert(format!("cpu{cpu} deferred-ready list"));
        }
        // Every head, not only the ones ReadySummary names: a thread queued without its
        // summary bit is never picked, which is one way to lose it.
        let summary = read(prcb + off::PRCB_READY_SUMMARY, 1).map_or(0, |w| field(&w, 0, 4));
        let mut ready = 0;
        for priority in 0..32u64 {
            let head = prcb + off::PRCB_READY_LISTS + priority * 16;
            for link in list(read, head, MAX_THREADS) {
                ready += 1;
                let bit = if summary >> priority & 1 == 1 { "" } else { " WITHOUT ITS ReadySummary BIT" };
                queued
                    .entry(link - off::T_WAIT_LIST_ENTRY)
                    .or_insert(format!("cpu{cpu} ready list {priority}{bit}"));
            }
        }
        lines.push(format!(
            "processor {cpu}: current=0x{current:x} next=0x{next:x} idle=0x{idle:x} ReadySummary=0x{summary:x} ready={ready} deferred={}",
            deferred.len()
        ));
    }
    let lists_complete = kpcrs.len() >= cpus && cpus > 0;
    if !lists_complete {
        lines.push(format!(
            "only {} of {cpus} CPU(s) sampled in kernel mode: ON-NO-LIST is not judged",
            kpcrs.len()
        ));
    }

    // Any thread leads to its process, and that process to the ring of all of them.
    let mut processes: Vec<Process> = Vec::new();
    let mut seen = BTreeSet::new();
    for thread in seeds {
        let Some(base) = read(thread + off::T_APC_PROCESS, 1).and_then(|w| w.first().copied()) else {
            continue;
        };
        let links = base.wrapping_add(off::P_LINKS);
        if process(read, base).is_none() {
            continue;
        }
        let mut ring = vec![links];
        ring.extend(list(read, links, MAX_PROCESSES));
        for link in ring {
            let base = link.wrapping_sub(off::P_LINKS);
            if seen.insert(base) {
                processes.extend(process(read, base));
            }
        }
    }
    if processes.is_empty() {
        lines.push("no process reachable from any CPU's current thread".into());
        return lines.join("\n");
    }
    processes.sort_by_key(|p| p.pid);
    let mut total = 0;
    for p in &processes {
        let signaled = read(p.base, 1).map_or(0, |w| field(&w, off::SIGNAL_STATE, 4));
        lines.push(format!("pid {} {} 0x{:x} SignalState={signaled}", p.pid, p.name, p.base));
        for link in list(read, p.base + off::P_THREAD_LIST, MAX_THREADS) {
            total += 1;
            if total > MAX_THREADS {
                lines.push(format!("  (stopped at {MAX_THREADS} threads)"));
                return lines.join("\n");
            }
            lines.extend(thread(
                read,
                link.wrapping_sub(off::T_THREAD_LIST_ENTRY),
                &queued,
                lists_complete,
                now,
                ticks,
            ));
        }
    }
    lines.push(format!("{} process(es), {total} thread(s)", processes.len()));
    lines.join("\n")
}
fn thread(
    read: &mut Reader,
    base: u64,
    queued: &BTreeMap<u64, String>,
    lists_complete: bool,
    now: Option<u64>,
    ticks: Option<u32>,
) -> Vec<String> {
    let Some(t) = read(base, THREAD_WORDS).filter(|t| t.len() == THREAD_WORDS) else {
        return vec![format!("  thread 0x{base:x} unreadable")];
    };
    if field(&t, 0, 1) as u8 != THREAD_OBJECT {
        return vec![format!("  0x{base:x} is not a thread (Header.Type {})", field(&t, 0, 1))];
    }
    let state = field(&t, off::T_STATE, 1) as u8;
    let mut labels = Vec::new();
    let place = queued.get(&base);
    if matches!(state, 1 | 3 | 7) && place.is_none() && lists_complete {
        labels.push("ON-NO-LIST");
    }
    let mut detail = Vec::new();
    if state == WAITING {
        let first = field(&t, off::T_WAIT_BLOCK_LIST, 8);
        let mut at = first;
        for _ in 0..64 {
            if !kernel(at) {
                break;
            }
            let Some(block) = read(at, 6) else { break };
            let object = field(&block, off::WB_OBJECT, 8);
            let key = field(&block, 0x28, 2);
            let kind = if field(&block, 0x2a, 1) == 0 { "all" } else { "any" };
            if object == base + off::T_TIMER {
                let due = field(&t, off::T_TIMER + off::TIMER_DUE, 8);
                let inserted = field(&t, off::T_TIMER + 3, 1) != 0;
                let fired = field(&t, off::T_TIMER + off::SIGNAL_STATE, 4) != 0;
                let late = now.map(|n| (n as i64).wrapping_sub(due as i64) as f64 / 1e7);
                if inserted && late.is_some_and(|l| l > 1.0) {
                    labels.push("OVERDUE-TIMER");
                }
                if !inserted && !fired {
                    labels.push("TIMER-GONE");
                }
                detail.push(format!(
                    "    timer inserted={inserted} signaled={fired} due=0x{due:x}{}",
                    late.map_or(String::new(), |l| if l >= 0.0 {
                        format!(" ({l:.1}s ago)")
                    } else {
                        format!(" (in {:.1}s)", -l)
                    })
                ));
            } else if let Some(header) = read(object, 1).filter(|_| kernel(object)) {
                let signal = field(&header, off::SIGNAL_STATE, 4) as u32 as i32;
                if signal > 0 && kind == "any" {
                    labels.push("SIGNALED-OBJECT");
                }
                detail.push(format!(
                    "    waits ({kind}, key {key}) on 0x{object:x} type={} SignalState={signal}",
                    field(&header, 0, 1)
                ));
            } else {
                detail.push(format!("    waits ({kind}, key {key}) on 0x{object:x} (unreadable)"));
            }
            at = field(&block, off::WB_NEXT, 8);
            if at == first {
                break;
            }
        }
    }
    // Where it sleeps: words of its saved kernel stack that point into the kernel's image.
    let stack = field(&t, off::T_KERNEL_STACK, 8);
    if state != 2 && kernel(stack) {
        let code: Vec<String> = read(stack, 96)
            .unwrap_or_default()
            .into_iter()
            .filter(|w| (0xffff_f800_0020_0000..0xffff_f800_0100_0000).contains(w))
            .take(14)
            .map(|w| format!("{w:x}"))
            .collect();
        if !code.is_empty() {
            detail.push(format!("    stack 0x{stack:x}: {}", code.join(" ")));
        }
    }
    // Base, decrement and switches tell a starved thread (long Ready below busier ones) from a
    // lost one; WaitTime is the tick it last became Ready or began to wait.
    let since = ticks.map_or("?".into(), |now| {
        now.wrapping_sub(field(&t, off::T_WAIT_TIME, 4) as u32).to_string()
    });
    let mut out = vec![format!(
        "  tid {} 0x{base:x} {}({state}) Prio={}/{}-{} Switches={} InStateTicks={since} StackResident={} WaitReason={} WaitStatus=0x{:x} SwapBusy={} NextProcessor={} DeferredProcessor={} Affinity=0x{:x} [{}]{}",
        field(&t, off::T_CID_THREAD, 8),
        state_name(state),
        field(&t, off::T_PRIORITY, 1),
        field(&t, off::T_BASE_PRIORITY, 1),
        field(&t, off::T_PRIORITY_DECREMENT, 1),
        field(&t, off::T_CONTEXT_SWITCHES, 4),
        field(&t, off::T_STACK_RESIDENT, 1),
        field(&t, off::T_WAIT_REASON, 1),
        field(&t, off::T_WAIT_STATUS, 8),
        field(&t, off::T_SWAP_BUSY, 1),
        field(&t, off::T_NEXT_PROCESSOR, 1),
        field(&t, off::T_DEFERRED_PROCESSOR, 1),
        field(&t, off::T_AFFINITY, 8),
        place.map_or("no list", String::as_str),
        labels.iter().map(|l| format!(" <<{l}>>")).collect::<String>()
    )];
    out.extend(detail);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const KPCR: u64 = 0xffff_f800_004d_c000;
    const SYSTEM: u64 = 0xffff_fa80_0000_1000;
    const SWEEP: u64 = 0xffff_fa80_0000_2000;
    const CHILD: u64 = 0xffff_fa80_0000_3000;
    const HEAD: u64 = 0xffff_f800_006a_dc18;
    const RUNNER: u64 = 0xffff_fa80_0001_0000;
    const SLEEPER: u64 = 0xffff_fa80_0002_0000;
    #[derive(Default)]
    struct Guest(BTreeMap<u64, u64>);
    impl Guest {
        fn put(&mut self, at: u64, value: u64) {
            self.0.insert(at, value);
        }
        fn byte(&mut self, at: u64, value: u8) {
            let word = self.0.entry(at & !7).or_insert(0);
            let shift = (at % 8) * 8;
            *word = *word & !(0xff << shift) | u64::from(value) << shift;
        }
        fn thread(&mut self, at: u64, owner: u64, tid: u64, state: u8) {
            self.byte(at, THREAD_OBJECT);
            self.byte(at + off::T_STATE, state);
            self.put(at + off::T_APC_PROCESS, owner);
            self.put(at + off::T_CID_THREAD, tid);
            self.put(owner + off::P_THREAD_LIST, at + off::T_THREAD_LIST_ENTRY);
            self.put(at + off::T_THREAD_LIST_ENTRY, owner + off::P_THREAD_LIST);
        }
        fn show(&self, cpus: usize) -> String {
            // Unwritten memory near a structure reads as zero; anything else is unmapped.
            let mut read = |at: u64, n: usize| {
                kernel(at).then(|| {
                    (0..n as u64).map(|i| self.0.get(&(at + i * 8)).copied().unwrap_or(0)).collect()
                })
            };
            report(&mut read, &[(0, KPCR)], cpus, Some(500 * 10_000_000))
        }
    }
    /// System runs on the CPU; the sweeper waits for its child process, with a timeout.
    fn guest(state: u8, child_signaled: bool, timer_inserted: bool, due_secs: u64) -> Guest {
        let mut g = Guest::default();
        let prcb = KPCR + off::PRCB_IN_KPCR;
        g.put(prcb + off::PRCB_CURRENT, RUNNER);
        for p in 0..32 {
            let head = prcb + off::PRCB_READY_LISTS + p * 16;
            g.put(head, head);
        }
        let ring = [SYSTEM, SWEEP, CHILD];
        for (i, p) in ring.iter().enumerate() {
            g.byte(*p, PROCESS_OBJECT);
            g.put(p + off::P_PID, 4 + i as u64 * 100);
            g.put(p + off::P_THREAD_LIST, p + off::P_THREAD_LIST);
            g.put(p + off::P_LINKS, ring.get(i + 1).map_or(HEAD, |n| n + off::P_LINKS));
        }
        g.put(HEAD, SYSTEM + off::P_LINKS);
        g.put(SWEEP + off::P_NAME, u64::from_le_bytes(*b"sweep.ex"));
        g.thread(RUNNER, SYSTEM, 8, 2);
        g.thread(SLEEPER, SWEEP, 112, state);
        g.byte(SLEEPER + off::T_PRIORITY, 9);
        g.byte(SLEEPER + off::T_BASE_PRIORITY, 8);
        g.byte(SLEEPER + off::T_WAIT_TIME, 200);
        g.put(off::TICK_COUNT, 1000);
        g.byte(CHILD + off::SIGNAL_STATE, child_signaled as u8);
        let (object, timer) = (SLEEPER + 0xf8, SLEEPER + 0xf8 + 3 * 0x30);
        g.put(SLEEPER + off::T_WAIT_BLOCK_LIST, object);
        for (block, target, next) in [(object, CHILD, timer), (timer, SLEEPER + off::T_TIMER, object)] {
            g.put(block + off::WB_OBJECT, target);
            g.put(block + off::WB_NEXT, next);
            g.byte(block + 0x2a, 1);
        }
        g.byte(SLEEPER + off::T_TIMER + 3, timer_inserted as u8);
        g.put(SLEEPER + off::T_TIMER + off::TIMER_DUE, due_secs * 10_000_000);
        // State shares the wait blocks' padding: written last, as the kernel's union has it.
        g.byte(SLEEPER + off::T_STATE, state);
        g
    }
    #[test]
    fn a_healthy_wait_carries_no_label() {
        let text = guest(WAITING, false, true, 600).show(1);
        assert!(text.contains("pid 104 sweep.ex"), "{text}");
        assert!(text.contains("tid 112") && text.contains("Waiting(5)"), "{text}");
        assert!(text.contains("type=3 SignalState=0") && text.contains("(in 100.0s)"), "{text}");
        assert!(text.contains("3 process(es), 2 thread(s)"), "{text}");
        assert!(!text.contains("<<"), "{text}");
        assert!(text.contains("TickCount=1000") && text.contains("Prio=9/8-0"), "{text}");
        assert!(text.contains("InStateTicks=800 "), "{text}");
    }
    #[test]
    fn a_missed_exit_wake_and_a_dead_timer_are_told_apart() {
        let missed = guest(WAITING, true, true, 600).show(1);
        assert!(missed.contains("<<SIGNALED-OBJECT>>") && !missed.contains("TIMER"), "{missed}");
        let overdue = guest(WAITING, false, true, 120).show(1);
        assert!(overdue.contains("<<OVERDUE-TIMER>>") && overdue.contains("(380.0s ago)"), "{overdue}");
        let gone = guest(WAITING, false, false, 120).show(1);
        assert!(gone.contains("<<TIMER-GONE>>"), "{gone}");
    }
    #[test]
    fn a_ready_thread_is_lost_only_when_every_cpus_lists_were_read() {
        for state in [1, 3, 7] {
            assert!(guest(state, true, false, 120).show(1).contains("<<ON-NO-LIST>>"));
        }
        let partial = guest(1, true, false, 120).show(2);
        assert!(!partial.contains("<<ON-NO-LIST>>") && partial.contains("only 1 of 2"), "{partial}");
        let prcb = KPCR + off::PRCB_IN_KPCR;
        let entry = SLEEPER + off::T_WAIT_LIST_ENTRY;
        let mut g = guest(1, true, false, 120);
        let head = prcb + off::PRCB_READY_LISTS + 8 * 16;
        g.put(head, entry);
        g.put(entry, head);
        let queued = g.show(1);
        assert!(!queued.contains("<<ON-NO-LIST>>"), "{queued}");
        assert!(queued.contains("cpu0 ready list 8 WITHOUT ITS ReadySummary BIT"), "{queued}");
        let mut g = guest(7, true, false, 120);
        g.put(prcb + off::PRCB_DEFERRED, entry);
        assert!(g.show(1).contains("cpu0 deferred-ready list"));
    }
    #[test]
    fn an_unreadable_guest_says_so() {
        let text = report(&mut |_, _| None, &[(0, KPCR)], 1, None);
        assert!(text.contains("unreadable") && text.contains("no process reachable"), "{text}");
    }
    /// The assembler header is generated from the same C structures; a field that moves there
    /// moved here too. Skipped where amd64 was never configured.
    #[test]
    fn layout_matches_ksamd64() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let Ok(text) = std::fs::read_to_string(root.join("build-amd64/sdk/include/asm/ksamd64.inc")) else {
            eprintln!("skipped: no build-amd64 ksamd64.inc");
            return;
        };
        for (name, ours) in [
            ("ThPriority", off::T_PRIORITY),
            ("ThContextSwitches", off::T_CONTEXT_SWITCHES),
            ("ThState", off::T_STATE),
            ("ThWaitTime", off::T_WAIT_TIME),
            ("ThPriorityDecrement", off::T_PRIORITY_DECREMENT),
            ("ThTimer", off::T_TIMER),
            ("ThNextProcessor", off::T_NEXT_PROCESSOR),
            ("ThWaitReason", off::T_WAIT_REASON),
            ("KTHREAD_KernelStack", off::T_KERNEL_STACK),
            ("PbCurrentThread", off::PRCB_CURRENT),
            ("PbReadySummary", off::PRCB_READY_SUMMARY),
        ] {
            let value = text
                .lines()
                .find_map(|l| l.strip_prefix(name)?.trim_start().strip_prefix('=')?.trim().strip_prefix("0x"))
                .unwrap_or_else(|| panic!("{name} is not in ksamd64.inc"));
            assert_eq!(u64::from_str_radix(value, 16).unwrap(), ours, "{name}");
        }
    }
}
