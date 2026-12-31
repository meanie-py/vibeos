//! What Rust's std needs from the system, part by part: each prints ok or FAIL. Windows 11 passes
//! all of it: `./vibeos-cli winref run <dir with ruststd.exe and a run.cmd>`.
use std::{cell::RefCell, collections::HashMap, env, fs, io::{Read, Seek, SeekFrom, Write}, net::{TcpListener, TcpStream, UdpSocket}, panic, process::{Command, Stdio}, sync::{atomic::{AtomicU32, Ordering::SeqCst}, mpsc, Arc, Barrier, Condvar, Mutex, Once, OnceLock, RwLock}, thread, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
type R = Result<(), Box<dyn std::error::Error + Send + Sync>>;
macro_rules! need { ($e:expr) => { if !$e { return Err(format!("line {}: {}", line!(), stringify!($e)).into()); } } }
struct Dropped(Arc<AtomicU32>);
impl Drop for Dropped { fn drop(&mut self) { self.0.fetch_add(1, SeqCst); } }

fn threads() -> R {
    let n = Arc::new(Mutex::new(0)); let b = Arc::new(Barrier::new(8));
    let t: Vec<_> = (0..8).map(|_| { let (n, b) = (n.clone(), b.clone()); thread::spawn(move || { b.wait(); for _ in 0..1000 { *n.lock().unwrap() += 1; } }) }).collect();
    for t in t { t.join().map_err(|_| "join")?; }
    need!(*n.lock().unwrap() == 8000);
    let name = thread::Builder::new().name("named".into()).stack_size(256 << 10).spawn(|| thread::current().name().map(str::to_owned))?.join().unwrap();
    need!(name.as_deref() == Some("named"));
    let mut a = [1, 2, 3]; thread::scope(|s| { for x in &mut a { s.spawn(move || *x *= 2); } }); need!(a == [2, 4, 6]);
    need!(thread::available_parallelism()?.get() >= 1); Ok(())
}
fn sync() -> R {
    let p = Arc::new((Mutex::new(false), Condvar::new())); let q = p.clone();
    let t = thread::spawn(move || { thread::sleep(Duration::from_millis(30)); *q.0.lock().unwrap() = true; q.1.notify_all(); });
    let g = p.1.wait_while(p.0.lock().unwrap(), |x| !*x).unwrap(); need!(*g); drop(g); t.join().unwrap();
    let r = p.1.wait_timeout(p.0.lock().unwrap(), Duration::from_millis(40)).unwrap().1; need!(r.timed_out());
    let l = RwLock::new(1); { let (a, b) = (l.read().unwrap(), l.read().unwrap()); need!(*a + *b == 2); } *l.write().unwrap() = 5; need!(*l.read().unwrap() == 5);
    static O: Once = Once::new(); static L: OnceLock<u32> = OnceLock::new(); O.call_once(|| ()); need!(O.is_completed() && *L.get_or_init(|| 7) == 7);
    let (tx, rx) = mpsc::channel(); thread::spawn(move || for i in 0..100 { tx.send(i).unwrap() }); need!(rx.iter().sum::<i32>() == 4950);
    let t = thread::spawn(|| { thread::park(); 9 }); t.thread().unpark(); need!(t.join().unwrap() == 9); Ok(())
}
fn tls() -> R {
    thread_local!(static V: RefCell<Option<Dropped>> = const { RefCell::new(None) });
    let n = Arc::new(AtomicU32::new(0));
    for _ in 0..4 { let n = n.clone(); thread::spawn(move || V.with(|v| *v.borrow_mut() = Some(Dropped(n)))).join().unwrap(); }
    need!(n.load(SeqCst) == 4); Ok(())
}
fn unwinding() -> R {
    let n = Arc::new(AtomicU32::new(0)); let m = n.clone();
    let e = panic::catch_unwind(move || { let _d = Dropped(m); let v: Vec<u8> = vec![]; let i = env::args().count() + 5; v[i] }).unwrap_err();
    need!(n.load(SeqCst) == 1); need!(e.downcast_ref::<String>().is_some_and(|s| s.contains("out of bounds")));
    need!(thread::spawn(|| panic!("in a thread")).join().is_err());
    let m = Mutex::new(0); let _ = panic::catch_unwind(panic::AssertUnwindSafe(|| { let _g = m.lock().unwrap(); panic!("holding a lock") })); need!(m.is_poisoned()); Ok(())
}
fn time() -> R {
    // Two clocks: if they disagree, a clock is wrong and not the sleep. The system time moves in ticks.
    let (t, s) = (Instant::now(), SystemTime::now()); thread::sleep(Duration::from_millis(50)); let (d, w) = (t.elapsed(), s.elapsed());
    if d < Duration::from_millis(45) || d >= Duration::from_secs(5) { return Err(format!("a sleep of 50 ms took {d:?} by Instant, {w:?} by SystemTime").into()); }
    need!(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() > 1_600_000_000); Ok(())
}
fn files() -> R {
    // The live CD's %TEMP% is on the CD.
    let sub = format!("ruststd-{}", std::process::id()); let mut d = env::temp_dir().join(&sub);
    if fs::create_dir_all(d.join("a/b")).is_err() { d = std::path::Path::new("C:\\TEMP").join(&sub); fs::create_dir_all(d.join("a/b"))?; } let p = d.join("f \u{fc}.txt");
    let mut f = fs::OpenOptions::new().read(true).write(true).create_new(true).open(&p)?; f.write_all(b"hello world")?; f.seek(SeekFrom::Start(6))?; let mut s = String::new(); f.read_to_string(&mut s)?; need!(s == "world");
    f.set_len(5)?; f.sync_all()?; need!(f.metadata()?.len() == 5); 
    // FAT keeps even seconds and rounds up, so the time can lie up to 2 s ahead.
    let age = f.metadata()?.modified()?.elapsed().unwrap_or_else(|e| e.duration()); need!(age < Duration::from_secs(3600)); let g = f.try_clone()?; drop((f, g));
    need!(fs::OpenOptions::new().write(true).create_new(true).open(&p).unwrap_err().kind() == std::io::ErrorKind::AlreadyExists);
    need!(fs::File::open(d.join("none")).unwrap_err().kind() == std::io::ErrorKind::NotFound);
    fs::copy(&p, d.join("copy"))?; fs::rename(d.join("copy"), d.join("a/moved"))?; need!(fs::read(d.join("a/moved"))? == b"hello");
    fs::write(d.join("over"), "x")?; fs::rename(d.join("a/moved"), d.join("over"))?; need!(fs::read_to_string(d.join("over"))? == "hello");
    need!(fs::read_dir(&d)?.count() == 3); need!(fs::canonicalize(&p)?.is_absolute());
    let mut m = fs::metadata(&p)?.permissions(); m.set_readonly(true); fs::set_permissions(&p, m.clone())?; need!(fs::metadata(&p)?.permissions().readonly());
    #[allow(clippy::permissions_set_readonly_false)] m.set_readonly(false); fs::set_permissions(&p, m)?; fs::remove_file(&p)?; fs::remove_dir_all(&d)?; need!(!d.exists()); Ok(())
}
fn environment() -> R {
    need!(env::current_exe()?.is_absolute() && env::current_dir()?.is_absolute()); need!(env::var_os("PATH").is_some() && env::vars_os().count() > 3);
    unsafe { env::set_var("RUSTSTD_X", "\u{e4}") }; need!(env::var("RUSTSTD_X")? == "\u{e4}"); unsafe { env::remove_var("RUSTSTD_X") }; need!(env::var_os("RUSTSTD_X").is_none()); Ok(())
}
fn random() -> R { let m: HashMap<_, _> = (0..1000).map(|i| (i, i * 2)).collect(); need!(m[&500] == 1000 && m.len() == 1000); Ok(()) }
fn processes() -> R {
    let o = Command::new(env::current_exe()?).arg("child").arg("a \"b\" c").env("RUSTSTD_CHILD", "yes").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().and_then(|mut c| { c.stdin.take().unwrap().write_all(b"input")?; c.wait_with_output() })?;
    need!(o.status.code() == Some(42)); need!(o.stdout == b"a \"b\" c|yes|input"); need!(o.stderr == b"err");
    let mut c = Command::new(env::current_exe()?).arg("sleep").spawn()?; need!(c.try_wait()?.is_none()); c.kill()?; need!(!c.wait()?.success()); Ok(())
}
fn tcp() -> R {
    let l = TcpListener::bind("127.0.0.1:0")?; let a = l.local_addr()?;
    let t = thread::spawn(move || -> std::io::Result<()> { let (mut s, _) = l.accept()?; let mut b = [0; 4]; s.read_exact(&mut b)?; b.reverse(); s.write_all(&b) });
    let mut s = TcpStream::connect_timeout(&a, Duration::from_secs(10))?; s.set_nodelay(true)?; s.set_read_timeout(Some(Duration::from_secs(10)))?; s.write_all(b"ping")?; let mut b = vec![]; s.read_to_end(&mut b)?; need!(b == b"gnip"); t.join().unwrap()?; Ok(())
}
fn udp() -> R {
    let (a, b) = (UdpSocket::bind("127.0.0.1:0")?, UdpSocket::bind("127.0.0.1:0")?); a.send_to(b"x", b.local_addr()?)?; b.set_read_timeout(Some(Duration::from_secs(10)))?; let mut v = [0; 8]; let (n, from) = b.recv_from(&mut v)?; need!(n == 1 && from == a.local_addr()?);
    b.set_read_timeout(Some(Duration::from_millis(50)))?; need!(b.recv_from(&mut v).is_err()); Ok(())
}
fn resolve() -> R { use std::net::ToSocketAddrs; need!(("localhost", 80).to_socket_addrs()?.next().is_some()); Ok(()) }

#[link(name = "kernel32")]
extern "system" { fn OutputDebugStringA(s: *const u8); }
fn say(s: &str) { println!("{s}"); let mut z = s.as_bytes().to_vec(); z.extend(b"\n\0"); unsafe { OutputDebugStringA(z.as_ptr()) } }
fn main() {
    let a: Vec<String> = env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("child") => { let mut s = String::new(); std::io::stdin().read_to_string(&mut s).unwrap(); print!("{}|{}|{s}", a[2], env::var("RUSTSTD_CHILD").unwrap()); eprint!("err"); std::process::exit(42) }
        Some("sleep") => { thread::sleep(Duration::from_secs(60)); return }
        _ => {}
    }
    panic::set_hook(Box::new(|_| ()));
    let all: &[(&str, fn() -> R)] = &[("random", random), ("time", time), ("environment", environment), ("threads", threads), ("sync", sync), ("thread locals", tls), ("unwinding", unwinding), ("files", files), ("processes", processes), ("tcp", tcp), ("udp", udp), ("resolve", resolve)];
    let mut bad = 0;
    for (n, f) in all {
        say(&format!("[RUSTSTD] {n} ...")); let t = Instant::now();
        let r = panic::catch_unwind(f).unwrap_or_else(|e| Err(format!("panic: {:?}", e.downcast_ref::<String>().map(String::as_str).or(e.downcast_ref::<&str>().copied())).into()));
        match r { Ok(()) => say(&format!("[RUSTSTD] {n} ok, {} ms", t.elapsed().as_millis())), Err(e) => { bad += 1; say(&format!("[RUSTSTD] FAIL {n}: {e}")) } }
    }
    say(&format!("[RUSTSTD] done {}, {bad} failed", if bad == 0 { "PASS" } else { "FAIL" }));
    std::process::exit((bad != 0) as i32)
}
