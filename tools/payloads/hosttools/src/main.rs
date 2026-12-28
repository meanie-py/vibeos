//! hosttools: runs the command lines in \commands.txt of the disk that has one, and reports
//! what each printed, its exit code and its time. `{D}` in a line is that disk, e.g. `E:`.
//! A folder as
//! argument stands for the disk. `= text` below a line: its output must have the text. `cd` and `set A=B` last until the end.
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::{Duration, Instant};

#[link(name = "kernel32")]
extern "system" {
    fn OutputDebugStringA(s: *const u8);
}
fn say(s: &str) {
    println!("{s}");
    let mut z = s.replace('\0', "?").into_bytes();
    z.extend(b"\n\0");
    // SAFETY: z ends in a 0.
    unsafe { OutputDebugStringA(z.as_ptr()) }
}

const LIMIT: Duration = Duration::from_secs(1200);

/// Splits at spaces outside quotes.
fn split(line: &str) -> Vec<String> {
    let (mut words, mut word, mut quoted) = (vec![], String::new(), false);
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ' ' if !quoted => {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word))
                }
            }
            c => word.push(c),
        }
    }
    if !word.is_empty() {
        words.push(word)
    }
    words
}

/// Runs a line and gives its output, or what went wrong.
fn run(line: &str) -> Result<String, String> {
    let words = split(line);
    let mut child = Command::new(&words[0])
        .args(&words[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("did not start: {e}"))?;
    let (send, receive) = channel::<String>();
    let pipes: [Box<dyn Read + Send>; 2] = [Box::new(child.stdout.take().unwrap()), Box::new(child.stderr.take().unwrap())];
    for mut pipe in pipes {
        let send = send.clone();
        std::thread::spawn(move || {
            let mut text = vec![];
            let _ = pipe.read_to_end(&mut text);
            let _ = send.send(String::from_utf8_lossy(&text).into_owned());
        });
    }
    drop(send);
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if start.elapsed() > LIMIT {
            let _ = child.kill();
            return Err(format!("still running after {} s", LIMIT.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(100));
        if start.elapsed().as_millis() % 30_000 < 100 {
            say(&format!("[HOSTTOOLS] ... {} s", start.elapsed().as_secs()));
        }
    };
    let mut out = String::new();
    // A grandchild can hold a pipe open.
    loop {
        match receive.recv_timeout(Duration::from_secs(10)) {
            Ok(text) => out += &text,
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {
                out += "(a pipe is still open)";
                break;
            }
        }
    }
    for line in out.lines().take(60) {
        say(&format!("[HOSTTOOLS] | {line}"));
    }
    if !status.success() {
        return Err(format!("exit code {:#x}", status.code().unwrap_or(-1)));
    }
    Ok(out)
}

fn main() {
    let disk = std::env::args().nth(1).or_else(|| ('C'..='Z').map(|c| format!("{c}:")).find(|d| std::path::Path::new(&format!("{d}\\commands.txt")).is_file()));
    let Some(disk) = disk else {
        say("[HOSTTOOLS] done FAIL: no disk with commands.txt");
        std::process::exit(1)
    };
    say(&format!("[HOSTTOOLS] the tools are on {disk}"));
    let list = std::fs::read_to_string(format!("{disk}\\commands.txt")).unwrap().replace("{D}", &disk);
    let (mut good, mut bad, mut last) = (0, 0, String::new());
    for line in list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(want) = line.strip_prefix("= ") {
            if !last.contains(want) {
                bad += 1;
                say(&format!("[HOSTTOOLS] FAIL the output has no {want:?}"));
            }
            continue;
        }
        if let Some((name, value)) = line.strip_prefix("set ").and_then(|l| l.split_once('=')) {
            std::env::set_var(name, value);
            continue;
        }
        if let Some(dir) = line.strip_prefix("cd ") {
            let _ = std::fs::create_dir_all(dir);
            if let Err(e) = std::env::set_current_dir(dir) {
                bad += 1;
                say(&format!("[HOSTTOOLS] FAIL cd {dir}: {e}"));
            }
            continue;
        }
        say(&format!("[HOSTTOOLS] > {line}"));
        let start = Instant::now();
        let result = run(line);
        let ms = start.elapsed().as_millis();
        last = match result {
            Ok(out) => {
                good += 1;
                say(&format!("[HOSTTOOLS] ok, {ms} ms"));
                out
            }
            Err(e) => {
                bad += 1;
                say(&format!("[HOSTTOOLS] FAIL {line}: {e}, {ms} ms"));
                String::new()
            }
        };
    }
    say(&format!("[HOSTTOOLS] done {}, {good} ok, {bad} failed", if bad == 0 { "PASS" } else { "FAIL" }));
}
