//! What a cargo cell edge spends its time on, from the process names the memory sampler
//! already walks every 100 ms: cargo itself, the build script, nested cargo, the artifact
//! store, C compiles, rustc, or the linker. An edge's record used to hold one elapsed time,
//! so nobody could say whether a warm cell's four seconds were compiling or overhead.
use std::time::Duration;

/// In order of precedence: a linker runs under rustc, rustc under a nested cargo, and all of
/// them under the build script, and the innermost one is what the cell is waiting for.
pub const STEPS: [&str; 7] = [
    "link",
    "rustc",
    "c_compile",
    "store",
    "nested_cargo",
    "build_script",
    "cargo",
];

/// The index in `STEPS` of what a process tree with these `/proc/<pid>/comm` names is doing.
/// The kernel cuts a name to 15 bytes.
pub fn of(comms: &[String]) -> usize {
    let any = |f: fn(&str) -> bool| comms.iter().any(|c| f(c.trim_end()));
    if any(|c| matches!(c, "ld" | "lld" | "ld.lld" | "lld-link" | "rust-lld")) {
        0
    } else if any(|c| c == "rustc" || c == "sccache") {
        // The client of a cached compile: its rustc, on a miss, runs under the server.
        1
    } else if any(|c| c == "ccache" || c == "cc1" || c.starts_with("clang") || c.contains("-clang") || c.contains("-w64-mingw32-")) {
        2
    } else if any(|c| c == "vibeos-build" || c == "build-infra") {
        3
    } else if comms.iter().filter(|c| c.trim_end() == "cargo").count() > 1 {
        4
    } else if any(|c| c.starts_with("build-script")) {
        5
    } else {
        6
    }
}

/// Time per step. Each interval between two samples belongs to what the later one saw, and
/// the last, cut short by the exit, to what the one before it saw.
#[derive(Default)]
pub struct Steps {
    spent: [Duration; STEPS.len()],
    at: Option<usize>,
}
impl Steps {
    pub fn saw(&mut self, step: usize, interval: Duration) {
        self.spent[step] += interval;
        self.at = Some(step);
    }
    pub fn ended(&mut self, interval: Duration) {
        self.spent[self.at.unwrap_or(STEPS.len() - 1)] += interval;
    }
    pub fn json(&self) -> String {
        let fields: Vec<String> = STEPS
            .iter()
            .zip(self.spent)
            .filter(|(_, d)| !d.is_zero())
            .map(|(name, d)| format!("\"{name}\":{}", d.as_millis()))
            .collect();
        format!("{{{}}}", fields.join(","))
    }
}

pub fn comms(pids: &std::collections::HashSet<u32>) -> Vec<String> {
    pids.iter()
        .filter_map(|pid| std::fs::read_to_string(format!("/proc/{pid}/comm")).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_innermost_tool_names_the_step() {
        let step = |comms: &[&str]| {
            STEPS[of(&comms.iter().map(|c| format!("{c}\n")).collect::<Vec<_>>())]
        };
        assert_eq!(step(&["cargo"]), "cargo");
        assert_eq!(step(&["cargo", "build-script-bu"]), "build_script");
        assert_eq!(step(&["cargo", "build-script-bu", "cargo"]), "nested_cargo");
        assert_eq!(step(&["cargo", "build-script-bu", "vibeos-build"]), "store");
        assert_eq!(step(&["cargo", "build-script-bu", "x86_64-w64-ming", "clang-20"]), "c_compile");
        assert_eq!(step(&["cargo", "build-script-bu", "cargo", "host-jobs", "sccache"]), "rustc");
        assert_eq!(step(&["cargo", "host-jobs", "rustc", "clang", "ld.lld"]), "link");
        assert_eq!(step(&[]), "cargo");
    }

    #[test]
    fn steps_add_up_to_the_time_given() {
        let ms = Duration::from_millis;
        let mut s = Steps::default();
        s.saw(6, ms(100));
        s.saw(5, ms(100));
        s.saw(5, ms(100));
        s.ended(ms(40));
        assert_eq!(s.json(), "{\"build_script\":240,\"cargo\":100}");
        let mut short = Steps::default();
        short.ended(ms(30));
        assert_eq!(short.json(), "{\"cargo\":30}");
    }
}
