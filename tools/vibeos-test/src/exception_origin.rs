//! Where the trouble of a program that ended with an exception began.
//!
//! The exit code is the LAST exception. When a program faults and the code that reports the
//! fault faults too, the exit code names the follow-up: conformance 20270101-125405-uHfmJU
//! ended explorer with 0xC0000005, and the log shows 0xC0000006 in ntdll first.
//!
//! The source is the report kernel32 prints for an exception nobody handled ("Unhandled
//! exception", its code, the registers). The kernel's `[UEXC]` records are not used: they hold the
//! handled exceptions too, without saying which are which or whose they are. A fault inside the
//! reporting code is reported again, further down the same stack, so the first report of that
//! sequence is the cause.

use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

/// How far down the stack the next report of a sequence is at most. Dispatcher and reporting
/// code take about 0x12d0 bytes on arm64; this leaves room for two reports lost in between.
const REPORT_STACK: u64 = 0x4000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exception {
    pub code: u32,
    pub pc: u64,
}

struct Report {
    code: u32,
    pc: u64,
    sp: u64,
    /// The TEB, which only arm64's registers show (X18).
    thread: Option<u64>,
}

static REGISTERS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"ExceptionCode: +([0-9a-f]{8})\b|CS:RIP [0-9a-f]+:([0-9a-f]+)|\bPC:  ([0-9a-f]+) ",
        r"|\b(?:RSP|SP): +([0-9a-f]+)\b|\bX18: ([0-9a-f]+) "
    ))
    .unwrap()
});
static EXIT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"\[PS\] exit: pid \d+ \(([^)]+)\) status=0x([0-9a-f]+)",
        r"|ExitStatus=0xF{8}([0-9A-F]{8})\[PS\] PspExitThread: Teb=0x[0-9A-F]{16}",
        r"\[PS\] PspExitThread: StartAddress=0x[0-9A-F]{16}\[PS\] PspExitThread: Image=([\w.-]+)"
    ))
    .unwrap()
});

/// The reports in `log`, in order; None for one whose lines are mixed up with another's.
fn reports(log: &str) -> Vec<Option<Report>> {
    log.split("Unhandled exception")
        .skip(1)
        .map(|text| {
            let (mut code, mut pc, mut sp, mut thread) = (None, None, None, None);
            for c in REGISTERS.captures_iter(text) {
                let hex = |i: usize| {
                    c.get(i)
                        .and_then(|m| u64::from_str_radix(m.as_str(), 16).ok())
                };
                let (slot, value) = match (hex(1), hex(2).or(hex(3)), hex(4), hex(5)) {
                    (Some(v), ..) => (&mut code, v),
                    (_, Some(v), ..) => (&mut pc, v),
                    (_, _, Some(v), _) => (&mut sp, v),
                    (.., Some(v)) => (&mut thread, v),
                    _ => continue,
                };
                if slot.replace(value).is_some() {
                    return None;
                }
            }
            Some(Report {
                code: u32::try_from(code?).ok()?,
                pc: pc?,
                sp: sp?,
                thread,
            })
        })
        .collect()
}

/// The exception that began the end of `image`, whose end with `status` the log reports by byte
/// `end`. None when the log doesn't say: no report with that code, a report of another program
/// that ended the same way in between, or a mixed-up report where the sequence begins.
pub fn of(serial: &str, image: &str, status: u32, end: usize) -> Option<Exception> {
    let log = serial.get(..end)?;
    let all = reports(log);
    let mut first = all
        .iter()
        .rposition(|r| r.as_ref().is_some_and(|r| r.code == status))?;
    // Another program that ended with this code since then owns the report. The threads can't
    // tell: a process's other threads end first, and two processes' TEBs have the same address.
    let since = log.match_indices("Unhandled exception").nth(first)?.0;
    for c in EXIT.captures_iter(&log[since..]) {
        let name = c.get(1).or(c.get(4))?.as_str();
        let code = u32::from_str_radix(c.get(2).or(c.get(3))?.as_str(), 16).ok()?;
        if code == status && !name.eq_ignore_ascii_case(image) {
            return None;
        }
    }
    let last = all[first].as_ref()?;
    let (mut sp, thread) = (last.sp, last.thread);
    // A mixed-up report inside the sequence changes nothing; one right before its beginning may
    // be the beginning.
    let mut mixed = false;
    for (i, r) in all[..first].iter().enumerate().rev() {
        let Some(r) = r else {
            mixed = true;
            continue;
        };
        if r.thread != thread {
            continue;
        }
        if r.sp <= sp || r.sp - sp > REPORT_STACK {
            break;
        }
        (first, sp, mixed) = (i, r.sp, false);
    }
    if mixed {
        return None;
    }
    all[first].as_ref().map(|r| Exception {
        code: r.code,
        pc: r.pc,
    })
}

/// The module a user address lies in and the offset in it, by the base addresses the 64-bit
/// system DLLs are linked at (`sdk/cmake/baseaddress64.cmake`).
pub fn module_at(bases: &str, pc: u64) -> Option<(String, u64)> {
    bases
        .lines()
        .filter_map(|l| {
            let mut w = l
                .trim()
                .strip_prefix("set(baseaddress_")?
                .split([' ', ')'])
                .filter(|w| !w.is_empty());
            let name = w.next()?;
            let base = u64::from_str_radix(w.next()?.strip_prefix("0x")?, 16).ok()?;
            Some((name.to_owned(), pc.checked_sub(base)?))
        })
        .min_by_key(|(_, offset)| *offset)
        // The bases are 16 MiB apart; anything above the last one is no system DLL.
        .filter(|(_, offset)| *offset < 0x100_0000)
}

/// `0xC0000006 at ntdll!RtlpFindAndCommitPages`, the form the gate looks up in the roadmap. Without
/// symbols the place is `ntdll+0x303E4`, which names it for a reader but never matches an entry,
/// since offsets move with every build.
pub fn describe(repo: &Path, arch: &str, e: &Exception) -> String {
    let bases =
        std::fs::read_to_string(repo.join("sdk/cmake/baseaddress64.cmake")).unwrap_or_default();
    let place = match module_at(&bases, e.pc) {
        None => format!("{:#x}", e.pc),
        Some((module, offset)) => match function(repo, arch, &module, e.pc) {
            Some(name) => format!("{module}!{name}"),
            None => format!("{module}+{offset:#X}").replace("0X", "0x"),
        },
    };
    format!("first exception 0x{:08X} at {place}", e.code)
}

/// The function at `pc`, from the symbols of this tree's own build of the module.
fn function(repo: &Path, arch: &str, module: &str, pc: u64) -> Option<String> {
    let file = format!("{module}.dll");
    let path = [format!("dll/{module}"), format!("dll/win32/{module}")]
        .iter()
        .map(|d| format!("build-{arch}/{d}/{file}"))
        .find(|p| repo.join(p).is_file())?;
    let module = crate::verdict::Module {
        base: 0,
        end: 0,
        name: file,
        path,
        unique: true,
    };
    let (name, at, _) = crate::verdict::lookup_symbol_live(repo, arch, &module, pc)?;
    (pc - at < 0x20000).then(|| plain(&name).to_owned())
}

/// The function's own name in a Rust symbol: the last `<length><identifier>` of
/// `_RNvNtCs9Dtna5Wue1_8rtl_heap4heap25RtlpDeCommitFreeBlockTail`. Other names stay as they are.
fn plain(symbol: &str) -> &str {
    if !symbol.starts_with("_R") {
        return symbol;
    }
    let (mut at, mut name) = (2, symbol);
    while let Some(digits) = symbol[at..].find(|c: char| c.is_ascii_digit()) {
        let from = at + digits;
        let n = symbol[from..]
            .bytes()
            .take_while(u8::is_ascii_digit)
            .count();
        // An identifier that begins with a digit or `_` has a `_` in front.
        let start = from + n + usize::from(symbol[from + n..].starts_with('_'));
        let end = symbol[from..from + n]
            .parse()
            .ok()
            .and_then(|l: usize| start.checked_add(l));
        match end.and_then(|e| symbol.get(start..e)) {
            Some(id) if id.len() > 1 && !id.starts_with(|c: char| c.is_ascii_digit()) => {
                name = id;
                at = start + id.len();
            }
            _ => at = from + n,
        }
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arm64(code: u32, pc: u64, sp: u64, teb: u64) -> String {
        format!(
            "Unhandled exception[+  124.186] \nExceptionCode:    {code:x}\nPC:  {pc:x}   LR:  1   SP:  {sp:x}   FP:  2\n\
             X0:  1   X1:  0   X2:  10f   X3:  0\nX16: 7f   X17: ff   X18: {teb:x}   CPSR: 20000000\n"
        )
    }
    fn amd64(code: u32, pc: u64, sp: u64) -> String {
        format!(
            "Unhandled exception\nExceptionCode:    {code:x}\nCS:RIP 33:{pc:x}\nDS 2b ES 2b FS 53 GS 2b\n\
             RDX: 0   RBP: 1   RSI: 2   RSP: {sp:x}\nEFLAGS: 00000246\n"
        )
    }
    fn arm64_end(image: &str, status: u32, teb: u64) -> String {
        format!("[PS] PspExitThread: ExitStatus=0xFFFFFFFF{status:08X}[PS] PspExitThread: Teb=0x{teb:016X}[PS] PspExitThread: StartAddress=0x000007FF00000000[PS] PspExitThread: Image={image}[+  126.3] \n")
    }
    const TEB: u64 = 0x7FF_FFFF_E000;
    const NTDLL: u64 = 0x7FF_B700_0000;
    /// conformance 20270101-125405-uHfmJU, explorer's end; the kernel's record of an exception a
    /// service handled long before stands a little higher on a stack at the same address.
    fn example() -> String {
        "[UEXC] Code=0xFFFFFFFFC0000005[UEXC] PC=0x0000000140002840[UEXC] SP=0x000000000012FC10\n"
            .to_owned()
            + &arm64(0xC000_0006, NTDLL + 0x303E4, 0x12_D9D0, TEB)
            + &arm64(0xC000_0005, NTDLL + 0x30474, 0x12_C710, TEB)
            // Another thread in between.
            + &arm64(0xC000_0005, 0x1_4000_0000, 0x92_FD70, TEB - 0x2000)
            + &arm64(0xC000_0005, NTDLL + 0x30380, 0x12_B460, TEB)
    }
    fn cause(log: &str) -> Option<(u32, u64)> {
        of(log, "explorer.exe", 0xC000_0005, log.len()).map(|e| (e.code, e.pc))
    }
    const FIRST: Option<(u32, u64)> = Some((0xC000_0006, NTDLL + 0x303E4));

    #[test]
    fn the_first_report_of_the_final_sequence_is_the_cause() {
        let end = arm64_end("explorer.exe", 0xC000_0005, TEB);
        assert_eq!(cause(&example()), FIRST);
        // A process's other threads end before the one that reported.
        let other = arm64_end("explorer.exe", 0xC000_0005, TEB - 0x6000);
        assert_eq!(cause(&(example() + &other + &end)), FIRST);
        // A program that ended earlier, on a stack at the same addresses.
        let earlier = arm64(0xC000_0005, 1, 0x12_D000, TEB);
        assert_eq!(cause(&(earlier + &example() + &end)), FIRST);
        // Nothing after the end counts.
        let log = example();
        let more = log.clone() + &arm64(0xC000_0005, 1, 0x100, TEB);
        let e = of(&more, "explorer.exe", 0xC000_0005, log.len()).unwrap();
        assert_eq!(e.code, 0xC000_0006);
    }

    #[test]
    fn amd64_reports_are_read_the_same_way() {
        let log = amd64(0xC000_0006, NTDLL + 0x3647B, 0x12_E000)
            + &amd64(0xC000_0005, NTDLL + 1, 0x12_D000)
            + "[PS] exit: pid 604 (explorer.exe) status=0xc0000005\n";
        assert_eq!(cause(&log), Some((0xC000_0006, NTDLL + 0x3647B)));
        // Another program ended with that code after the last report: the report is its own.
        let other = log.replace("(explorer.exe)", "(sol.exe)");
        assert_eq!(cause(&other), None);
    }

    #[test]
    fn what_the_log_does_not_say_is_not_guessed() {
        assert_eq!(cause(""), None);
        // No report with the exit code.
        assert_eq!(cause(&arm64(0x8000_0002, 1, 0x1000, TEB)), None);
        // Two reports mixed up where the sequence begins.
        let mixed = "Unhandled exception\nExceptionCode:    c0000006\nExceptionCode:    c0000005\n";
        assert_eq!(cause(&(mixed.to_owned() + &example())), None);
        // In the middle of it they hide nothing.
        let log = example() + mixed + &arm64(0xC000_0005, 2, 0x12_8F10, TEB);
        assert_eq!(cause(&log), FIRST);
        // The report is another program's.
        assert_eq!(
            cause(&(example() + &arm64_end("sol.exe", 0xC000_0005, TEB))),
            None
        );
    }

    #[test]
    fn a_rust_symbol_gives_the_functions_own_name() {
        assert_eq!(
            plain("_RNvNtCs9Dtna5Wue1_8rtl_heap4heap25RtlpDeCommitFreeBlockTail"),
            "RtlpDeCommitFreeBlockTail"
        );
        assert_eq!(plain("RtlAllocateHeap"), "RtlAllocateHeap");
    }

    #[test]
    fn an_address_gets_its_module_from_the_link_bases() {
        let bases = "set(baseaddress_ntdll      0x7ffb7000000) # above\nset(baseaddress_kernel32 0x7ffb6000000)\n";
        assert_eq!(
            module_at(bases, NTDLL + 0x303E4),
            Some(("ntdll".into(), 0x303E4))
        );
        assert_eq!(
            module_at(bases, 0x7FF_B600_0123),
            Some(("kernel32".into(), 0x123))
        );
        assert_eq!(module_at(bases, 0x1_4001_30E0), None);
        assert_eq!(module_at(bases, 0x7FF_F000_0000), None);
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("sdk/cmake")).unwrap();
        std::fs::write(d.path().join("sdk/cmake/baseaddress64.cmake"), bases).unwrap();
        let log = example();
        let e = of(&log, "explorer.exe", 0xC000_0005, log.len()).unwrap();
        assert_eq!(
            describe(d.path(), "arm64", &e),
            "first exception 0xC0000006 at ntdll+0x303E4"
        );
    }
}
