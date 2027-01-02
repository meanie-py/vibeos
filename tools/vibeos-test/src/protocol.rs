//! Native serial and QMP transports. Serial is drained for its entire lifetime.
use crate::{Error, Result};
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs},
    os::unix::net::{UnixListener, UnixStream},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub enum Stream {
    Tcp(TcpStream),
    Unix(UnixStream),
}
impl Stream {
    pub fn clone_stream(&self) -> Result<Self> {
        Ok(match self {
            Self::Tcp(s) => Self::Tcp(s.try_clone()?),
            Self::Unix(s) => Self::Unix(s.try_clone()?),
        })
    }
    pub fn timeout(&self, v: Option<Duration>) -> Result<()> {
        match self {
            Self::Tcp(s) => {
                s.set_read_timeout(v)?;
                s.set_write_timeout(v)?
            }
            Self::Unix(s) => {
                s.set_read_timeout(v)?;
                s.set_write_timeout(v)?
            }
        }
        Ok(())
    }
    pub fn shutdown(&self) {
        let _ = match self {
            Self::Tcp(s) => s.shutdown(Shutdown::Both),
            Self::Unix(s) => s.shutdown(Shutdown::Both),
        };
    }
}
impl Read for Stream {
    fn read(&mut self, v: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Tcp(s) => s.read(v),
            Self::Unix(s) => s.read(v),
        }
    }
}
impl Write for Stream {
    fn write(&mut self, v: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Tcp(s) => s.write(v),
            Self::Unix(s) => s.write(v),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::Tcp(s) => s.flush(),
            Self::Unix(s) => s.flush(),
        }
    }
}
pub enum Listener {
    Tcp(TcpListener),
    Unix(UnixListener),
}
impl Listener {
    pub fn tcp(host: &str, port: u16) -> Result<(Self, u16)> {
        let s = TcpListener::bind((host, port))?;
        s.set_nonblocking(true)?;
        let p = s.local_addr()?.port();
        Ok((Self::Tcp(s), p))
    }
    pub fn unix(path: &Path) -> Result<Self> {
        match fs::remove_file(path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        let s = UnixListener::bind(path)?;
        s.set_nonblocking(true)?;
        Ok(Self::Unix(s))
    }
    pub fn accept(&self, timeout: Duration) -> Result<Stream> {
        let end = Instant::now() + timeout;
        loop {
            let r = match self {
                Self::Tcp(s) => s.accept().map(|(s, _)| Stream::Tcp(s)),
                Self::Unix(s) => s.accept().map(|(s, _)| Stream::Unix(s)),
            };
            match r {
                Ok(s) => return Ok(s),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(e.into()),
            }
            if Instant::now() >= end {
                return Err(Error::new("socket accept timed out"));
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}
fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|b| char::from(*b)).collect()
}
#[cfg(test)]
fn unicode_offset(text: &str, count: usize) -> usize {
    text.char_indices()
        .nth(count)
        .map(|x| x.0)
        .unwrap_or(text.len())
}

/// QEMU on Windows writes a chardev's `logfile` in text mode: a `\r` goes before every `\n`.
/// This takes it out again, over any split into chunks.
#[derive(Default)]
struct TextMode {
    held: bool,
}
impl TextMode {
    fn undo(&mut self, raw: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(raw.len());
        for &byte in raw {
            if std::mem::take(&mut self.held) && byte != b'\n' {
                out.push(b'\r');
            }
            if byte == b'\r' {
                self.held = true;
            } else {
                out.push(byte);
            }
        }
        out
    }
}
/// Where `raw` goes on after `received`; None if it does not begin with exactly that.
fn copy_offset(raw: &[u8], received: &[u8], text_mode: bool) -> Option<usize> {
    let mut at = 0;
    for &want in received {
        let added = text_mode && raw.get(at..at + 2) == Some(b"\r\n");
        at += usize::from(added);
        if raw.get(at) != Some(&want) {
            return None;
        }
        at += 1;
    }
    Some(at)
}

struct SerialBuffer {
    bytes: Vec<u8>,
    last: Instant,
    dead: bool,
    /// What ended the reader and when, if it was the connection.
    end: Option<(String, chrono::DateTime<chrono::Local>)>,
    error: Option<String>,
}
pub struct SerialClient {
    listener: Option<Listener>,
    writer: Option<Stream>,
    shared: Arc<Mutex<SerialBuffer>>,
    closed: Arc<AtomicBool>,
    reader: Option<JoinHandle<()>>,
    pos: usize,
    pub partial_output: String,
    tee: Option<PathBuf>,
    stamp: bool,
    file: Option<PathBuf>,
    alive: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    external_alive: Arc<AtomicBool>,
    /// Why the text comes from QEMU's own copy now, once the connection is gone.
    on_copy: Option<String>,
    debugger: Debugger,
}
/// Answers the kernel debugger's prompts (`KD=KDBG`): the given commands in order, then `cont`,
/// and a space for "press any key".
#[derive(Clone, Default)]
struct Debugger {
    commands: VecDeque<String>,
    /// How far the text has been searched for prompts.
    searched: usize,
    answer: Option<Answer>,
}
#[derive(Clone)]
struct Answer {
    text: Vec<u8>,
    seen: Instant,
    /// When it was sent, and how long the text was by then.
    sent: Option<(Instant, usize)>,
}
impl Debugger {
    const PROMPT: &'static [u8] = b"kdb:>";
    const KEY: &'static [u8] = b"any other key to continue ---";
    const BUGCHECK: &'static [u8] = b"*** BUGCHECK";
    /// What to type now, if anything. The debugger drops what was typed before it reads, so an
    /// answer waits for a quiet line and goes again when nothing at all came back.
    fn due(&mut self, text: &[u8], quiet: Duration, now: Instant) -> Option<Vec<u8>> {
        let find = |what: &[u8]| {
            text[self.searched..]
                .windows(what.len())
                .rposition(|w| w == what)
                .map(|i| self.searched + i + what.len())
        };
        let (prompt, key) = (find(Self::PROMPT), find(Self::KEY));
        if let Some(end) = prompt.max(key) {
            self.searched = end;
            // After a bugcheck `cont` only leads back to the prompt. Nothing more to type: the
            // line falls silent and the run ends as it does without the debugger.
            if text.windows(Self::BUGCHECK.len()).any(|w| w == Self::BUGCHECK) {
                self.answer = None;
                return None;
            }
            let text = if prompt == Some(end) {
                let command = self.commands.pop_front().map(|c| with_pool_address(&c, text));
                (command.unwrap_or_else(|| "cont".into()) + "\n").into_bytes()
            } else {
                b" ".to_vec()
            };
            self.answer = Some(Answer { text, seen: now, sent: None });
        } else {
            // A prompt may arrive in two pieces.
            self.searched = self.searched.max(text.len().saturating_sub(Self::KEY.len()));
        }
        let answer = self.answer.as_mut()?;
        let go = match answer.sent {
            None => quiet >= Duration::from_millis(200) || now - answer.seen >= Duration::from_secs(1),
            Some((_, length)) if text.len() > length => {
                self.answer = None;
                return None;
            }
            Some((when, _)) => now - when >= Duration::from_secs(3),
        };
        go.then(|| {
            answer.sent = Some((now, text.len()));
            answer.text.clone()
        })
    }
}
/// `{pool}` in a command is the first block the last `!poolfind` listed.
fn with_pool_address(command: &str, text: &[u8]) -> String {
    if !command.contains("{pool}") {
        return command.into();
    }
    let text = String::from_utf8_lossy(text);
    let listed = text.rfind("Searching NonPaged pool").map_or("", |i| &text[i..]);
    let block = regex::Regex::new(r"(?m)^\s*([0-9a-fA-F]{16}) size:").unwrap();
    let address = block.captures(listed).map_or("0".into(), |c| c[1].to_owned());
    command.replace("{pool}", &format!("0x{address}"))
}
impl Default for SerialClient {
    fn default() -> Self {
        Self::new()
    }
}
impl SerialClient {
    pub fn new() -> Self {
        Self {
            listener: None,
            writer: None,
            shared: Arc::new(Mutex::new(SerialBuffer {
                bytes: Vec::new(),
                last: Instant::now(),
                dead: false,
                end: None,
                error: None,
            })),
            closed: Arc::new(AtomicBool::new(false)),
            reader: None,
            pos: 0,
            partial_output: String::new(),
            tee: None,
            stamp: std::env::var("VIBEOS_SERIAL_TIMESTAMPS").as_deref() == Ok("1"),
            file: None,
            alive: None,
            external_alive: Arc::new(AtomicBool::new(true)),
            on_copy: None,
            debugger: Debugger::default(),
        }
    }
    /// What to type at the kernel debugger's prompts, before `cont`.
    pub fn debugger_commands(&mut self, commands: impl IntoIterator<Item = String>) {
        self.debugger.commands = commands.into_iter().collect();
    }
    pub fn listen(&mut self, path: &Path) -> Result<()> {
        self.listener = Some(Listener::unix(path)?);
        Ok(())
    }
    pub fn listen_tcp(&mut self, host: &str, port: u16) -> Result<u16> {
        let (l, p) = Listener::tcp(host, port)?;
        self.listener = Some(l);
        Ok(p)
    }
    pub fn set_tee(&mut self, path: &Path, header: &str) -> Result<()> {
        let result = (|| -> std::io::Result<()> {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut f = File::create(path)?;
            f.write_all(header.as_bytes())?;
            f.flush()?;
            Ok(())
        })();
        if let Err(e) = result {
            let message = format!("serial tee {}: {e}", path.display());
            self.shared
                .lock()
                .unwrap()
                .error
                .get_or_insert(message.clone());
            return Err(Error::new(message).with_kind("OSError"));
        }
        self.tee = Some(path.into());
        Ok(())
    }
    pub fn set_external_alive(&self, value: bool) {
        self.external_alive.store(value, Ordering::Release);
    }
    pub fn follow_file(&mut self, path: &Path, alive: Arc<dyn Fn() -> bool + Send + Sync>) {
        self.file = Some(path.into());
        self.alive = Some(alive);
    }
    pub fn accept(&mut self, timeout: Duration) -> Result<()> {
        self.accept_with_probe(timeout, None)
    }
    fn refresh_liveness(&self, probe: &mut Option<&mut dyn FnMut() -> Result<bool>>) -> Result<()> {
        if let Some(callback) = probe.as_mut() {
            self.set_external_alive((**callback)()?);
        }
        Ok(())
    }
    pub fn accept_with_probe(
        &mut self,
        timeout: Duration,
        mut probe: Option<&mut dyn FnMut() -> Result<bool>>,
    ) -> Result<()> {
        if self.reader.is_some() {
            return Err("serial drainer already started".into());
        }
        let mut stream = None;
        let mut file = None;
        if let Some(path) = &self.file {
            let end = Instant::now() + timeout;
            while !path.exists() {
                self.refresh_liveness(&mut probe)?;
                if !self.external_alive.load(Ordering::Acquire) && !path.exists() {
                    return Err("Serial file producer exited before creating its output".into());
                }
                if Instant::now() >= end {
                    return Err(Error::new(format!(
                        "QEMU did not create {} within {}s",
                        path.display(),
                        timeout.as_secs_f64()
                    )));
                }
                thread::sleep(Duration::from_millis(50));
            }
            file = Some(File::open(path)?);
        } else {
            let s = self
                .listener
                .as_ref()
                .ok_or("serial listener not configured")?
                .accept(timeout)?;
            s.timeout(Some(Duration::from_millis(200)))?;
            self.writer = Some(s.clone_stream()?);
            stream = Some(s);
        }
        self.start_reader(stream, file, None);
        Ok(())
    }
    /// Go on from `copy`, QEMU's own log of the line, after the connection ended (`why`). It
    /// must begin with exactly what was received; from there on it is followed until QEMU ends
    /// (`set_external_alive(false)`).
    pub fn continue_from_copy(&mut self, copy: &Path, text_mode: bool, why: &str) -> Result<()> {
        if self.on_copy.is_some() {
            return Err("QEMU's copy of the serial line ended too".into());
        }
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
        let raw = fs::read(copy)?;
        let mut file = File::open(copy)?;
        {
            let mut b = self.shared.lock().unwrap();
            let at = copy_offset(&raw, &b.bytes, text_mode).ok_or_else(|| {
                Error::new(format!(
                    "QEMU's copy of the serial line ({} bytes) does not begin with the {} bytes received",
                    raw.len(),
                    b.bytes.len()
                ))
            })?;
            file.seek(SeekFrom::Start(at as u64))?;
            b.dead = false;
            b.end = None;
        }
        self.on_copy = Some(why.into());
        self.writer = None;
        self.alive = Some(Arc::new(|| true));
        self.start_reader(None, Some(file), text_mode.then(TextMode::default));
        Ok(())
    }
    pub fn on_copy(&self) -> Option<&str> {
        self.on_copy.as_deref()
    }
    fn start_reader(&mut self, mut stream: Option<Stream>, mut file: Option<File>, mut text_mode: Option<TextMode>) {
        // A copy lies on a Windows drive, where every look costs milliseconds.
        let look = Duration::from_millis(if self.on_copy.is_some() { 250 } else { 50 });
        let shared = self.shared.clone();
        let closed = self.closed.clone();
        let tee = self.tee.clone();
        let stamp = self.stamp;
        let alive = self.alive.clone();
        let external_alive = self.external_alive.clone();
        let mut debugger = self.debugger.clone();
        self.reader = Some(thread::spawn(move || {
            let tee_path = tee;
            let mut tee = match tee_path
                .as_ref()
                .map(|p| OpenOptions::new().append(true).open(p))
            {
                Some(Ok(file)) => Some(file),
                Some(Err(e)) => {
                    shared.lock().unwrap().error.get_or_insert_with(|| {
                        format!("serial tee {}: {e}", tee_path.as_ref().unwrap().display())
                    });
                    None
                }
                None => None,
            };
            let mut first = None;
            let mut bol = true;
            let mut buf = [0u8; 65536];
            // A producer may append its final bytes between read(0) and the
            // liveness observation. Re-read once AFTER observing its death;
            // only an EOF beyond that fence proves every final byte drained.
            let mut producer_finished = false;
            while !closed.load(Ordering::Acquire) {
                if let Some(s) = &mut stream {
                    let now = Instant::now();
                    let due = {
                        let b = shared.lock().unwrap();
                        debugger.due(&b.bytes, now.saturating_duration_since(b.last), now)
                    };
                    if let Some(answer) = due {
                        let _ = s.write_all(&answer);
                    }
                }
                let result = if let Some(s) = &mut stream {
                    s.read(&mut buf)
                } else {
                    file.as_mut().unwrap().read(&mut buf)
                };
                match result {
                    Ok(0) => {
                        if file.is_some() {
                            if external_alive.load(Ordering::Acquire)
                                && alive.as_ref().is_some_and(|a| a())
                            {
                                producer_finished = false;
                                thread::sleep(look);
                                continue;
                            }
                            if !producer_finished {
                                producer_finished = true;
                                continue;
                            }
                        }
                        if let Ok(mut b) = shared.lock() {
                            b.dead = true;
                            b.end = Some(("the connection was closed (end of stream)".into(), chrono::Local::now()));
                        }
                        break;
                    }
                    Ok(n) => {
                        let undone = text_mode.as_mut().map(|t| t.undo(&buf[..n]));
                        let data = undone.as_deref().unwrap_or(&buf[..n]);
                        let now = Instant::now();
                        let mut tee_error = None;
                        if let Some(f) = &mut tee {
                            let mut text = Vec::new();
                            if stamp {
                                let start = *first.get_or_insert(now);
                                let prefix =
                                    format!("[+{:9.3}] ", now.duration_since(start).as_secs_f64());
                                for &byte in data {
                                    if bol {
                                        text.extend_from_slice(prefix.as_bytes());
                                    }
                                    text.push(byte);
                                    bol = byte == b'\n' || byte == b'\r';
                                }
                            } else {
                                text.extend_from_slice(data);
                            }
                            if let Err(e) = f.write_all(&text).and_then(|_| f.flush()) {
                                tee_error = Some(format!(
                                    "serial tee {}: {e}",
                                    tee_path.as_ref().unwrap().display()
                                ));
                                tee = None;
                            }
                        }
                        // Publish each raw chunk and its log-I/O result under
                        // one mutex. No waiter can observe READY before learning
                        // that the requested durable write failed.
                        {
                            let mut b = shared.lock().unwrap();
                            b.bytes.extend_from_slice(data);
                            b.last = now;
                            if let Some(message) = tee_error {
                                b.error.get_or_insert(message);
                            }
                        }
                    }
                    Err(e)
                        if matches!(
                            e.kind(),
                            std::io::ErrorKind::WouldBlock
                                | std::io::ErrorKind::TimedOut
                                | std::io::ErrorKind::Interrupted
                        ) => {}
                    Err(e) => {
                        if closed.load(Ordering::Acquire) {
                            break;
                        }
                        // A connection does not come back from an error. The text so far is
                        // still handed over; `stopped` then gives the reason.
                        if stream.is_some() {
                            if let Ok(mut b) = shared.lock() {
                                b.dead = true;
                                b.end = Some((format!("the connection failed ({e})"), chrono::Local::now()));
                            }
                            break;
                        }
                        if let Ok(mut b) = shared.lock() {
                            b.error.get_or_insert_with(|| e.to_string());
                        }
                        thread::sleep(Duration::from_millis(50));
                    }
                }
            }
        }));
    }
    pub fn snapshot(&self) -> (String, Duration, bool) {
        let b = self.shared.lock().unwrap();
        (latin1(&b.bytes), b.last.elapsed(), b.dead)
    }
    pub fn read_until(&mut self, marker: &str, timeout: Duration) -> Result<String> {
        self.read_until_with_probe(marker, timeout, None)
    }
    pub fn read_until_with_probe(
        &mut self,
        marker: &str,
        timeout: Duration,
        mut probe: Option<&mut dyn FnMut() -> Result<bool>>,
    ) -> Result<String> {
        let start = self.pos;
        let end = Instant::now() + timeout;
        loop {
            self.refresh_liveness(&mut probe)?;
            let b = self.shared.lock().unwrap();
            if let Some(message) = &b.error {
                self.partial_output = latin1(&b.bytes[start..]);
                return Err(Error::new(message.clone()).with_kind("OSError"));
            }
            let window = latin1(&b.bytes[start..]);
            if let Some(index) = window.find(marker) {
                let end_byte = index + marker.len();
                let chars = window[..end_byte].chars().count();
                self.pos = start + chars;
                return Ok(window[..end_byte].to_owned());
            }
            let dead = b.dead;
            drop(b);
            if dead {
                self.partial_output = window;
                return Err("Serial socket closed".into());
            }
            if Instant::now() >= end {
                self.partial_output = window.clone();
                return Err(Error::new(format!(
                    "Timed out waiting for marker {marker:?} after {}s ({} bytes captured)",
                    timeout.as_secs_f64(),
                    window.chars().count()
                )));
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
    pub fn read_until_idle(
        &mut self,
        idle: Duration,
        timeout: Duration,
        min_bytes: usize,
    ) -> Result<String> {
        self.read_until_idle_with_probe(idle, timeout, min_bytes, None)
    }
    pub fn read_until_idle_with_probe(
        &mut self,
        idle: Duration,
        timeout: Duration,
        min_bytes: usize,
        mut probe: Option<&mut dyn FnMut() -> Result<bool>>,
    ) -> Result<String> {
        let start = self.pos;
        let end = Instant::now() + timeout;
        loop {
            self.refresh_liveness(&mut probe)?;
            let b = self.shared.lock().unwrap();
            if let Some(message) = &b.error {
                self.partial_output = latin1(&b.bytes[start..]);
                return Err(Error::new(message.clone()).with_kind("OSError"));
            }
            let window = latin1(&b.bytes[start..]);
            let done = b.bytes.len() - start >= min_bytes && b.last.elapsed() >= idle
                || b.dead && !window.is_empty();
            if done {
                self.pos = b.bytes.len();
                return Ok(window);
            }
            let dead = b.dead;
            drop(b);
            if probe.is_some() && dead {
                self.partial_output = window;
                return Err("Serial socket closed".into());
            }
            if Instant::now() >= end {
                self.partial_output = window;
                return Err("Timed out waiting for serial idle".into());
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
    pub fn read_available(&mut self, timeout: Duration) -> Result<String> {
        self.read_available_with_probe(timeout, None)
    }
    pub fn read_available_with_probe(
        &mut self,
        timeout: Duration,
        mut probe: Option<&mut dyn FnMut() -> Result<bool>>,
    ) -> Result<String> {
        let end = Instant::now() + timeout;
        loop {
            self.refresh_liveness(&mut probe)?;
            let b = self.shared.lock().unwrap();
            if let Some(message) = &b.error {
                self.partial_output = latin1(&b.bytes[self.pos..]);
                return Err(Error::new(message.clone()).with_kind("OSError"));
            }
            if b.bytes.len() > self.pos {
                let out = latin1(&b.bytes[self.pos..]);
                self.pos = b.bytes.len();
                return Ok(out);
            }
            let dead = b.dead;
            drop(b);
            if probe.is_some() && dead {
                return Ok(String::new());
            }
            if Instant::now() >= end {
                return Ok(String::new());
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
    pub fn send(&mut self, data: &[u8]) -> Result<()> {
        if self.file.is_some() {
            return Err("serial input is unavailable under record/replay (file transport)".into());
        }
        self.writer
            .as_mut()
            .ok_or("serial not connected")?
            .write_all(data)?;
        Ok(())
    }
    pub fn close(&mut self) {
        self.closed.store(true, Ordering::Release);
        if let Some(s) = self.writer.take() {
            s.shutdown();
        }
        if let Some(h) = self.reader.take() {
            let _ = h.join();
        }
        self.listener = None;
    }
    /// Why nothing can arrive any more: the reader has ended, though nobody closed this client.
    /// None while it reads, and as long as text it did read is still to be taken.
    pub fn stopped(&self) -> Option<String> {
        let taken = self.shared.lock().unwrap_or_else(|e| e.into_inner()).bytes.len() <= self.pos;
        self.ended().filter(|_| taken)
    }
    /// The same, whether or not its text has been taken.
    pub fn ended(&self) -> Option<String> {
        if self.closed.load(Ordering::Acquire) {
            return None;
        }
        let b = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        let why = match &b.end {
            Some((why, at)) => format!("{why} at {}", at.format("%H:%M:%S%.3f")),
            None if self.reader.as_ref().is_some_and(JoinHandle::is_finished) => "the reader thread ended".into(),
            None => return None,
        };
        Some(format!("{why}, after {} bytes, the last one {:.1}s ago", b.bytes.len(), b.last.elapsed().as_secs_f64()))
    }
    pub fn consumed_position(&self) -> usize {
        self.pos
    }
    pub fn set_consumed_position(&mut self, value: usize) -> Result<()> {
        if value > self.shared.lock().unwrap().bytes.len() {
            return Err("serial consume position past buffer".into());
        }
        self.pos = value;
        Ok(())
    }
}
impl Drop for SerialClient {
    fn drop(&mut self) {
        self.close();
    }
}

pub struct QmpClient {
    stream: Option<Stream>,
    listener: Option<Listener>,
    buffer: Vec<u8>,
    pub events: VecDeque<Value>,
    timeout: Duration,
}
impl Default for QmpClient {
    fn default() -> Self {
        Self::new()
    }
}
fn qmp_io_error(error: std::io::Error) -> Error {
    use std::io::ErrorKind;
    // A socket read deadline (SO_RCVTIMEO) expiring is WouldBlock on Linux, which prints as
    // "Resource temporarily unavailable (os error 11)": say that the reply was late instead,
    // so a slow savevm reads as a timeout. The kind stays QmpTransport, which the recorders
    // classify on; wait_event keys on "timed out".
    if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) {
        return Error::new(format!("QMP reply timed out: none before the socket deadline ({error})"))
            .with_kind("QmpTransport");
    }
    let closed = matches!(
        error.kind(),
        ErrorKind::BrokenPipe
            | ErrorKind::ConnectionReset
            | ErrorKind::ConnectionAborted
            | ErrorKind::UnexpectedEof
    );
    Error::new(error.to_string()).with_kind(if closed { "QmpClosed" } else { "QmpTransport" })
}
impl QmpClient {
    pub fn new() -> Self {
        Self {
            stream: None,
            listener: None,
            buffer: Vec::new(),
            events: VecDeque::new(),
            timeout: Duration::from_secs(10),
        }
    }
    pub fn connect(&mut self, path: &Path, timeout: Duration) -> Result<Value> {
        self.timeout = timeout;
        let s = Stream::Unix(UnixStream::connect(path)?);
        s.timeout(Some(timeout))?;
        self.stream = Some(s);
        self.handshake()
    }
    pub fn connect_tcp(&mut self, host: &str, port: u16, timeout: Duration) -> Result<Value> {
        self.timeout = timeout;
        let address = (host, port)
            .to_socket_addrs()?
            .next()
            .ok_or("QMP host resolved no address")?;
        let stream = Stream::Tcp(TcpStream::connect_timeout(&address, timeout)?);
        stream.timeout(Some(timeout))?;
        self.stream = Some(stream);
        self.handshake()
    }
    pub fn listen_tcp(&mut self, host: &str, port: u16) -> Result<u16> {
        let (l, p) = Listener::tcp(host, port)?;
        self.listener = Some(l);
        Ok(p)
    }
    pub fn accept(&mut self, timeout: Duration) -> Result<Value> {
        self.timeout = timeout;
        let s = self
            .listener
            .as_ref()
            .ok_or("QMP listener not configured")?
            .accept(timeout)?;
        s.timeout(Some(timeout))?;
        self.stream = Some(s);
        self.handshake()
    }
    fn remember(&mut self, v: Value) {
        if self.events.len() == 256 {
            self.events.pop_front();
        }
        self.events.push_back(v);
    }
    fn recv_one(&mut self) -> Result<Value> {
        loop {
            if let Some(n) = self.buffer.iter().position(|x| *x == b'\n') {
                let line = self.buffer.drain(..=n).collect::<Vec<_>>();
                if line.iter().all(u8::is_ascii_whitespace) {
                    continue;
                }
                return Ok(serde_json::from_slice(&line)?);
            }
            let mut buf = [0u8; 4096];
            let n = self
                .stream
                .as_mut()
                .ok_or("QMP not connected")?
                .read(&mut buf)
                .map_err(qmp_io_error)?;
            if n == 0 {
                return Err(Error::new("QMP socket closed").with_kind("QmpClosed"));
            }
            self.buffer.extend_from_slice(&buf[..n]);
            if self.buffer.len() > 16 * 1024 * 1024 {
                return Err("QMP response exceeds 16 MiB".into());
            }
        }
    }
    fn recv_reply(&mut self) -> Result<Value> {
        loop {
            let v = self.recv_one()?;
            if v.get("event").is_some() {
                self.remember(v);
            } else {
                return Ok(v);
            }
        }
    }
    fn send(&mut self, v: &Value) -> Result<()> {
        let mut bytes = serde_json::to_vec(v)?;
        bytes.push(b'\n');
        self.stream
            .as_mut()
            .ok_or("QMP not connected")?
            .write_all(&bytes)
            .map_err(qmp_io_error)?;
        Ok(())
    }
    fn checked(command: &str, v: Value) -> Result<Value> {
        if let Some(e) = v.get("error") {
            return Err(Error {
                kind: Some("QmpError".into()),
                message: json!({"command":command,"error":e}).to_string(),
            });
        }
        Ok(v)
    }
    fn handshake(&mut self) -> Result<Value> {
        let greeting = self.recv_reply()?;
        if greeting.get("QMP").is_none() {
            return Err("QMP greeting lacks QMP field".into());
        }
        self.send(&json!({"execute":"qmp_capabilities"}))?;
        Self::checked("qmp_capabilities", self.recv_reply()?)?;
        Ok(greeting)
    }
    pub fn execute(&mut self, command: &str, args: Value) -> Result<Value> {
        let mut v = json!({"execute":command});
        if args.as_object().is_some_and(|x| !x.is_empty()) {
            v["arguments"] = args;
        }
        self.send(&v)?;
        Self::checked(command, self.recv_reply()?)
    }
    /// Bulk transfers may need longer than interactive monitor requests. Restore
    /// the connection's normal deadline on both success and failure.
    pub fn execute_with_timeout(
        &mut self,
        command: &str,
        args: Value,
        timeout: Duration,
    ) -> Result<Value> {
        self.stream
            .as_ref()
            .ok_or("QMP not connected")?
            .timeout(Some(timeout))?;
        let result = self.execute(command, args);
        let restored = self
            .stream
            .as_ref()
            .ok_or("QMP not connected")?
            .timeout(Some(self.timeout));
        match result {
            Err(error) => Err(error),
            Ok(value) => {
                restored?;
                Ok(value)
            }
        }
    }
    pub fn hmp(&mut self, command: &str) -> Result<String> {
        let v = self.execute("human-monitor-command", json!({"command-line":command}))?;
        Ok(v["return"].as_str().unwrap_or("").to_owned())
    }
    /// `hmp` with a bulk deadline: savevm/loadvm write or read the guest's whole RAM, which
    /// outruns the interactive 10 s deadline on a large guest (the Chrome payload) on a loaded
    /// host.
    pub fn hmp_with_timeout(&mut self, command: &str, timeout: Duration) -> Result<String> {
        let v = self.execute_with_timeout(
            "human-monitor-command",
            json!({"command-line":command}),
            timeout,
        )?;
        Ok(v["return"].as_str().unwrap_or("").to_owned())
    }
    pub fn events_snapshot(&self) -> Value {
        json!(self.events)
    }
    pub fn saw_event(&self, name: &str) -> Option<Value> {
        self.events
            .iter()
            .rev()
            .find(|v| v["event"].as_str() == Some(name))
            .cloned()
    }
    pub fn wait_event(&mut self, name: &str, timeout: Duration) -> Result<Option<Value>> {
        if let Some(v) = self.saw_event(name) {
            return Ok(Some(v));
        }
        let end = Instant::now() + timeout;
        while Instant::now() < end {
            let left = end
                .saturating_duration_since(Instant::now())
                .min(Duration::from_secs(5));
            self.stream
                .as_ref()
                .ok_or("QMP not connected")?
                .timeout(Some(left))?;
            match self.recv_one() {
                Ok(v) => {
                    if v.get("event").is_some() {
                        let found = v["event"].as_str() == Some(name);
                        self.remember(v.clone());
                        if found {
                            self.stream.as_ref().unwrap().timeout(Some(self.timeout))?;
                            return Ok(Some(v));
                        }
                    }
                }
                Err(e) => {
                    if !e.message.contains("timed out")
                        && !e.message.contains("temporarily unavailable")
                    {
                        self.stream.as_ref().unwrap().timeout(Some(self.timeout))?;
                        return Err(e);
                    }
                }
            }
        }
        if let Some(s) = &self.stream {
            s.timeout(Some(self.timeout))?;
        }
        Ok(None)
    }
    pub fn close(&mut self) {
        if let Some(s) = self.stream.take() {
            s.shutdown();
        }
        self.listener = None;
    }
}
impl Drop for QmpClient {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_debuggers_prompts_are_answered_in_order() {
        let mut d = Debugger { commands: ["!poolfind Irp?".into(), "!pool {pool}".into()].into(), ..Default::default() };
        let (start, quiet) = (Instant::now(), Duration::from_millis(250));
        let at = |ms| start + Duration::from_millis(ms);
        let mut text = b"boot\nkdb".to_vec();
        assert_eq!(d.due(&text, quiet, at(0)), None);
        text.extend(b":> ");
        assert_eq!(d.due(&text, Duration::ZERO, at(10)), None, "the line isn't quiet yet");
        assert_eq!(d.due(&text, quiet, at(300)).unwrap(), b"!poolfind Irp?\n");
        assert_eq!(d.due(&text, quiet, at(900)), None, "once is enough");
        assert_eq!(d.due(&text, quiet, at(3400)).unwrap(), b"!poolfind Irp?\n", "it got lost");
        text.extend(b"!poolfind Irp?\nSearching NonPaged pool (fffffa8000000000 : fffffa8001000000) for Tag: Irp?\n");
        text.extend(b"fffffa8000123450 size:   10 previous size:    2  (Allocated)  Irp \n--- Press q to abort, any other key to continue ---");
        assert_eq!(d.due(&text, quiet, at(4000)).unwrap(), b" ");
        text.extend(b"\nkdb:> ");
        assert_eq!(d.due(&text, quiet, at(5000)).unwrap(), b"!pool 0xfffffa8000123450\n");
        text.extend(b"x\nkdb:> ");
        // Other processors may keep printing.
        assert_eq!(d.due(&text, Duration::ZERO, at(6000)), None);
        assert_eq!(d.due(&text, Duration::ZERO, at(7100)).unwrap(), b"cont\n");
        text.extend(b"cont\n");
        assert_eq!(d.due(&text, quiet, at(20000)), None);
        text.extend(b"*** BUGCHECK: 0x000000E2\nkdb:> ");
        assert_eq!(d.due(&text, quiet, at(21000)), None, "it would only stop again");
        assert_eq!(d.due(&text, quiet, at(30000)), None);
    }
    #[test]
    fn latin1_is_byte_preserving() {
        assert_eq!(latin1(&[b'a', 255]), "aÿ");
        assert_eq!(unicode_offset("aÿ", 2), 3);
    }
    /// The boot wait takes the text up to the marker, then the payload wait goes on reading,
    /// while the guest never pauses. On a busy machine, 40 times: nothing may be missing.
    /// (200 rounds with twice as many burners as CPUs passed as well, 2026-12-24.)
    #[test]
    fn no_byte_is_lost_between_the_boot_wait_and_the_next_reader() {
        let busy = Arc::new(AtomicBool::new(true));
        let burners: Vec<_> = (0..8)
            .map(|_| {
                let busy = busy.clone();
                thread::spawn(move || {
                    while busy.load(Ordering::Relaxed) {
                        std::hint::spin_loop();
                    }
                })
            })
            .collect();
        for round in 0..40 {
            let mut client = SerialClient::new();
            let port = client.listen_tcp("127.0.0.1", 0).unwrap();
            let guest = thread::spawn(move || {
                let mut line = TcpStream::connect(("127.0.0.1", port)).unwrap();
                let mut sent = String::new();
                for n in 0..400 {
                    let text = if n == 100 + round % 7 { "shell ready\n".into() } else { format!("line {n}\n") };
                    line.write_all(text.as_bytes()).unwrap();
                    sent += &text;
                }
                sent
            });
            client.accept(Duration::from_secs(60)).unwrap();
            let mut got = client.read_until("shell ready", Duration::from_secs(60)).unwrap();
            assert!(got.ends_with("shell ready"));
            while client.stopped().is_none() {
                got += &client.read_available(Duration::from_millis(20)).unwrap();
            }
            assert_eq!(got, guest.join().unwrap(), "round {round}");
        }
        busy.store(false, Ordering::Relaxed);
        for burner in burners {
            burner.join().unwrap();
        }
    }
    #[test]
    fn a_reader_that_ended_says_so_only_after_its_text_is_taken() {
        let mut client = SerialClient::new();
        assert!(client.stopped().is_none(), "nothing was ever connected");
        let port = client.listen_tcp("127.0.0.1", 0).unwrap();
        let mut line = TcpStream::connect(("127.0.0.1", port)).unwrap();
        client.accept(Duration::from_secs(60)).unwrap();
        assert!(client.stopped().is_none());
        line.write_all(b"cut in the mid").unwrap();
        drop(line);
        while !client.snapshot().2 {
            thread::sleep(Duration::from_millis(5));
        }
        assert!(client.stopped().is_none(), "there is text to take");
        assert_eq!(client.read_available(Duration::ZERO).unwrap(), "cut in the mid");
        let why = client.stopped().unwrap();
        assert!(why.starts_with("the connection was closed (end of stream) at "), "{why}");
        assert!(why.contains(", after 14 bytes, "), "{why}");
        client.close();
        assert!(client.stopped().is_none(), "closed on purpose");
    }
    #[test]
    fn a_connection_that_fails_is_told_from_one_that_was_closed() {
        let mut client = SerialClient::new();
        let port = client.listen_tcp("127.0.0.1", 0).unwrap();
        let mut line = TcpStream::connect(("127.0.0.1", port)).unwrap();
        client.accept(Duration::from_secs(60)).unwrap();
        line.write_all(b"text").unwrap();
        while client.snapshot().0 != "text" {
            thread::sleep(Duration::from_millis(5));
        }
        // Closing with no linger resets the connection.
        let linger = libc::linger { l_onoff: 1, l_linger: 0 };
        // SAFETY: a live socket, and a linger of the size given.
        let set = unsafe {
            libc::setsockopt(std::os::fd::AsRawFd::as_raw_fd(&line), libc::SOL_SOCKET, libc::SO_LINGER,
                std::ptr::from_ref(&linger).cast(), std::mem::size_of::<libc::linger>() as u32)
        };
        assert_eq!(set, 0);
        drop(line);
        while !client.snapshot().2 {
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(client.read_available(Duration::ZERO).unwrap(), "text");
        let why = client.stopped().unwrap();
        assert!(why.starts_with("the connection failed (Connection reset by peer"), "{why}");
        assert_eq!(client.read_available(Duration::ZERO).unwrap(), "", "not an I/O error of our own log");
    }
    #[test]
    fn a_copy_written_in_text_mode_is_undone_exactly() {
        let text: &[u8] = b"a\nb\r\nc\r\r\nd\re\n\n\rf\n";
        let mut raw = Vec::new();
        for &byte in text {
            if byte == b'\n' {
                raw.push(b'\r');
            }
            raw.push(byte);
        }
        for received in 0..=text.len() {
            let at = copy_offset(&raw, &text[..received], true).unwrap();
            for chunk in 1..=raw.len() {
                let mut mode = TextMode::default();
                let mut got = text[..received].to_vec();
                for part in raw[at..].chunks(chunk) {
                    got.extend(mode.undo(part));
                }
                assert_eq!(got, text, "after {received}, in chunks of {chunk}");
            }
            assert_eq!(copy_offset(text, &text[..received], false), Some(received));
        }
        assert_eq!(copy_offset(&raw, b"a\nX", true), None, "another line's copy");
        assert_eq!(copy_offset(b"a", b"a\n", true), None, "a copy that is too short");
    }
    #[test]
    fn a_broken_line_goes_on_from_the_copy_without_a_gap() {
        let dir = tempfile::tempdir().unwrap();
        let copy = dir.path().join("serial.copy");
        let mut client = SerialClient::new();
        let port = client.listen_tcp("127.0.0.1", 0).unwrap();
        client.set_tee(&dir.path().join("serial.log"), "").unwrap();
        let mut line = TcpStream::connect(("127.0.0.1", port)).unwrap();
        client.accept(Duration::from_secs(60)).unwrap();
        line.write_all(b"one\ntw").unwrap();
        drop(line);
        while client.ended().is_none() {
            thread::sleep(Duration::from_millis(5));
        }
        fs::write(&copy, b"another VM").unwrap();
        let wrong = client.continue_from_copy(&copy, true, "test").unwrap_err();
        assert!(wrong.message.contains("does not begin with the 6 bytes received"), "{}", wrong.message);
        assert!(client.ended().is_some(), "still ended, so the next read says it again");
        fs::write(&copy, b"one\r\ntwo\r\nshell").unwrap();
        client.continue_from_copy(&copy, true, "test").unwrap();
        assert!(client.ended().is_none());
        // QEMU goes on writing while a wait is under way.
        let mut more = OpenOptions::new().append(true).open(&copy).unwrap();
        let writer = thread::spawn(move || more.write_all(b" ready\r\nthree\r\n").unwrap());
        let mut got = client.read_until("shell ready", Duration::from_secs(60)).unwrap();
        writer.join().unwrap();
        client.set_external_alive(false);
        while client.stopped().is_none() {
            got += &client.read_available(Duration::from_millis(20)).unwrap();
        }
        assert_eq!(got, "one\ntwo\nshell ready\nthree\n");
        assert_eq!(fs::read_to_string(dir.path().join("serial.log")).unwrap(), got);
        assert!(client.continue_from_copy(&copy, true, "test").is_err(), "only once");
    }
    #[test]
    fn events_are_bounded() {
        let mut c = QmpClient::new();
        for n in 0..300 {
            c.remember(json!({"event":"STOP","n":n}));
        }
        assert_eq!(c.events.len(), 256);
        assert_eq!(c.saw_event("STOP").unwrap()["n"], 299);
    }
    #[test]
    fn lifetime_drainer_preserves_unread_bytes_and_marker_remainder() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("serial.sock");
        let mut client = SerialClient::new();
        client.listen(&path).unwrap();
        let writer = thread::spawn(move || {
            let mut stream = UnixStream::connect(path).unwrap();
            stream.write_all(b"READY\xffafter").unwrap();
            thread::sleep(Duration::from_millis(150));
        });
        client.accept(Duration::from_secs(1)).unwrap();
        thread::sleep(Duration::from_millis(50));
        assert_eq!(
            client.read_until("READY", Duration::from_secs(1)).unwrap(),
            "READY"
        );
        assert_eq!(
            client.read_available(Duration::from_secs(1)).unwrap(),
            "ÿafter"
        );
        writer.join().unwrap();
        client.close();
    }
    #[test]
    fn qmp_skips_and_retains_async_event_before_reply() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("qmp.sock");
        let listener = UnixListener::bind(&path).unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.write_all(b"{\"QMP\":{}}\n").unwrap();
            let mut input = std::io::BufReader::new(stream.try_clone().unwrap());
            use std::io::BufRead;
            for _ in 0..2 {
                let mut line = String::new();
                input.read_line(&mut line).unwrap();
                stream
                    .write_all(b"{\"event\":\"STOP\"}\n{\"return\":{}}\n")
                    .unwrap();
            }
        });
        let mut client = QmpClient::new();
        client.connect(&path, Duration::from_secs(1)).unwrap();
        client.execute("query-status", json!({})).unwrap();
        assert_eq!(client.saw_event("STOP").unwrap()["event"], "STOP");
        client.close();
        server.join().unwrap();
    }
}

// Append to protocol.rs. Uses the same native wait/parser and lifetime drainer.
#[cfg(test)]
mod serial_probe_controls {
    use super::*;
    #[test]
    fn file_death_fence_rereads_bytes_appended_after_the_first_eof() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("serial");
        fs::write(&path, b"before\n").unwrap();
        let final_path = path.clone();
        let appended = Arc::new(AtomicBool::new(false));
        let flag = appended.clone();
        let mut serial = SerialClient::new();
        serial.follow_file(
            &path,
            Arc::new(move || {
                // Runs precisely after read(0) but before the producer-dead branch.
                // Final bytes must be read again, never discarded as stale EOF.
                if !flag.swap(true, Ordering::AcqRel) {
                    let mut f = OpenOptions::new().append(true).open(&final_path).unwrap();
                    f.write_all(b"FINAL\n").unwrap();
                    f.flush().unwrap();
                }
                false
            }),
        );
        serial.accept(Duration::from_secs(1)).unwrap();
        assert_eq!(
            serial.read_until("FINAL", Duration::from_secs(1)).unwrap(),
            "before\nFINAL"
        );
        serial.close();
    }
    #[test]
    fn blocking_native_wait_refreshes_a_live_probe_and_preserves_partials() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("serial");
        fs::write(&path, b"partial progress").unwrap();
        let mut serial = SerialClient::new();
        serial.follow_file(&path, Arc::new(|| true));
        serial.accept(Duration::from_secs(1)).unwrap();
        let start = Instant::now();
        let mut calls = 0;
        let mut probe = || {
            calls += 1;
            Ok(start.elapsed() < Duration::from_millis(50))
        };
        let error = serial
            .read_until_with_probe("never", Duration::from_millis(800), Some(&mut probe))
            .unwrap_err();
        assert!(error.to_string().contains("closed"));
        assert!(calls > 1);
        assert_eq!(serial.partial_output, "partial progress");
        serial.close();
    }
}

// Append to protocol.rs. All I/O uses the actual native socket/file drainer.
#[cfg(test)]
mod serial_tee_controls {
    use super::*;
    #[test]
    fn failed_log_cannot_publish_a_successful_marker_and_does_not_stop_draining() {
        let d = tempfile::tempdir().unwrap();
        let socket = d.path().join("serial.sock");
        let mut serial = SerialClient::new();
        serial.set_tee(Path::new("/dev/full"), "").unwrap();
        serial.listen(&socket).unwrap();
        let mut writer = UnixStream::connect(&socket).unwrap();
        serial.accept(Duration::from_secs(1)).unwrap();
        writer.write_all(b"READY\n").unwrap();
        let error = serial
            .read_until("READY", Duration::from_secs(1))
            .unwrap_err();
        assert_eq!(error.kind.as_deref(), Some("OSError"));
        assert!(error.message.contains("serial tee /dev/full:"));
        assert!(serial.partial_output.contains("READY"));
        writer
            .write_all(b"raw evidence after failure\nEND")
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(1);
        while !serial.snapshot().0.ends_with("END") && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        let (raw, _, dead) = serial.snapshot();
        assert!(raw.ends_with("END"));
        assert!(!dead);
        assert!(serial
            .read_available(Duration::ZERO)
            .unwrap_err()
            .message
            .contains("/dev/full"));
        assert!(serial
            .read_until_idle(Duration::ZERO, Duration::from_secs(1), 0)
            .unwrap_err()
            .message
            .contains("/dev/full"));
        serial.close();
    }
}

#[cfg(test)]
mod bulk_timeout_controls {
    use super::*;
    #[test]
    fn bulk_timeout_restores_interactive_socket_deadline_on_success_and_error() {
        for reply in [
            json!({"return":{}}),
            json!({"error":{"class":"GenericError","desc":"controlled rejection"}}),
        ] {
            let (client, mut server) = UnixStream::pair().unwrap();
            let mut qmp = QmpClient::new();
            qmp.timeout = Duration::from_millis(250);
            client.set_read_timeout(Some(qmp.timeout)).unwrap();
            client.set_write_timeout(Some(qmp.timeout)).unwrap();
            let baseline = (
                client.read_timeout().unwrap(),
                client.write_timeout().unwrap(),
            );
            qmp.stream = Some(Stream::Unix(client));
            writeln!(server, "{reply}").unwrap();
            let result = qmp.execute_with_timeout("pmemsave", json!({}), Duration::from_secs(120));
            assert_eq!(result.is_err(), reply.get("error").is_some());
            let Stream::Unix(socket) = qmp.stream.as_ref().unwrap() else {
                panic!("wrong socket");
            };
            assert_eq!(socket.read_timeout().unwrap(), baseline.0);
            assert_eq!(socket.write_timeout().unwrap(), baseline.1);
        }
    }
}

#[cfg(test)]
mod reply_deadline_controls {
    use super::*;
    #[test]
    fn a_late_reply_is_a_timeout_not_eagain() {
        let (client, _server) = UnixStream::pair().unwrap();
        let mut qmp = QmpClient::new();
        qmp.timeout = Duration::from_millis(50);
        client.set_read_timeout(Some(qmp.timeout)).unwrap();
        qmp.stream = Some(Stream::Unix(client));
        let e = qmp.hmp("savevm ready").unwrap_err();
        assert!(e.message.starts_with("QMP reply timed out"), "{e:?}");
        assert_eq!(e.kind.as_deref(), Some("QmpTransport"), "{e:?}");
    }

    #[test]
    fn a_bulk_deadline_outlasts_the_interactive_one() {
        let (client, mut server) = UnixStream::pair().unwrap();
        let mut qmp = QmpClient::new();
        qmp.timeout = Duration::from_millis(50);
        client.set_read_timeout(Some(qmp.timeout)).unwrap();
        qmp.stream = Some(Stream::Unix(client));
        let late = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            writeln!(server, "{}", json!({"return":""})).unwrap();
            server
        });
        assert_eq!(qmp.hmp_with_timeout("savevm ready", Duration::from_secs(10)).unwrap(), "");
        drop(late.join());
    }
}
