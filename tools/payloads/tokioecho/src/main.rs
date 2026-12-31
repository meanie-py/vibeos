//! tokioecho: does tokio work in the guest. Its reactor (mio) polls sockets through
//! \Device\Afd and an I/O completion port, which no other program here does.
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::time::{sleep, timeout};

type R = Result<(), Box<dyn std::error::Error + Send + Sync>>;
macro_rules! need { ($e:expr) => { if !$e { return Err(format!("line {}: {}", line!(), stringify!($e)).into()); } } }

mod modes;
mod poll;
mod soerror;

async fn serve() -> std::io::Result<std::net::SocketAddr> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    tokio::spawn(async move {
        while let Ok((mut s, _)) = listener.accept().await {
            tokio::spawn(async move {
                let (mut r, mut w) = s.split();
                let _ = tokio::io::copy(&mut r, &mut w).await;
                let _ = w.shutdown().await;
            });
        }
    });
    Ok(addr)
}

/// One client: writes and reads at the same time, more than the socket buffers hold.
async fn client(addr: std::net::SocketAddr, seed: u8, len: usize) -> R {
    let data: Vec<u8> = (0..len).map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed)).collect();
    let (mut r, mut w) = TcpStream::connect(addr).await?.into_split();
    let sent = data.clone();
    let writer = tokio::spawn(async move { w.write_all(&sent).await?; w.shutdown().await });
    let mut back = Vec::new();
    r.read_to_end(&mut back).await?;
    writer.await??;
    need!(back == data);
    Ok(())
}

async fn timers() -> R {
    let start = Instant::now();
    sleep(Duration::from_millis(100)).await;
    need!(start.elapsed() >= Duration::from_millis(100));
    need!(timeout(Duration::from_millis(50), std::future::pending::<()>()).await.is_err());
    Ok(())
}
async fn echo() -> R { client(serve().await?, 1, 11).await }
async fn large() -> R { client(serve().await?, 2, 4 << 20).await }
/// A send on a non-blocking socket never waits: one thread fills the connection, then reads and writes
/// at both ends in turn.
async fn full() -> R {
    use std::io::{ErrorKind::WouldBlock, Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let mut w = std::net::TcpStream::connect(listener.local_addr()?)?;
    let (mut r, _) = listener.accept()?;
    w.set_nonblocking(true)?;
    let data: Vec<u8> = (0..3_000_000_u32).map(|i| (i ^ (i >> 8) ^ (i >> 16)) as u8).collect();
    let (mut sent, mut back, mut blocked) = (0, Vec::new(), 0);
    let mut some = [0; 5000];
    while sent < data.len() {
        let start = Instant::now();
        let end = data.len().min(sent + 3000);
        match w.write(&data[sent..end]) {
            Ok(n) => { need!(n > 0); sent += n }
            Err(e) if e.kind() == WouldBlock => {
                blocked += 1;
                let n = r.read(&mut some)?;
                need!(n > 0);
                back.extend_from_slice(&some[..n]);
            }
            Err(e) => return Err(e.into()),
        }
        need!(start.elapsed() < Duration::from_secs(5));
    }
    while back.len() < data.len() {
        let n = r.read(&mut some)?;
        need!(n > 0);
        back.extend_from_slice(&some[..n]);
    }
    need!(blocked > 0 && back == data);
    drop(w);
    need!(r.read(&mut some)? == 0);
    Ok(())
}
#[link(name = "ws2_32")]
extern "system" { fn setsockopt(s: usize, level: i32, name: i32, value: *const i32, n: i32) -> i32; }

/// The peer reads nothing: shutdown and closesocket still return at once, and it gets every byte
/// later. The third time the send buffer is made smaller while bytes wait in it.
async fn leave() -> R {
    use std::io::{ErrorKind::WouldBlock, Read, Write};
    use std::os::windows::io::AsRawSocket;
    for how in 0..3 {
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        let mut w = std::net::TcpStream::connect(listener.local_addr()?)?;
        let (mut r, _) = listener.accept()?;
        w.set_nonblocking(true)?;
        let mut sent = 0_usize;
        // Full means full twice, with time in between for the data to move on.
        let mut full = 0;
        while full < 2 {
            let part: Vec<u8> = (sent..sent + 3000).map(|i| (i ^ (i >> 8)) as u8).collect();
            match w.write(&part) {
                Ok(n) => { sent += n; full = 0 }
                Err(e) if e.kind() == WouldBlock => { full += 1; std::thread::sleep(Duration::from_millis(300)) }
                Err(e) => return Err(e.into()),
            }
        }
        if how == 2 {
            // SAFETY: the value outlives the call.
            need!(unsafe { setsockopt(w.as_raw_socket() as usize, 0xffff, 0x1001, &1000, 4) } == 0);
        }
        let start = Instant::now();
        let kept = if how == 0 { w.shutdown(std::net::Shutdown::Write)?; Some(w) } else { drop(w); None };
        let took = start.elapsed();
        say(&format!("[TOKIOECHO] leave {how}: {sent} bytes waiting, returned after {} ms", took.as_millis()));
        need!(took < Duration::from_secs(2));
        let mut back = Vec::new();
        r.read_to_end(&mut back)?;
        need!(back.len() == sent && back.iter().enumerate().all(|(i, b)| *b == (i ^ (i >> 8)) as u8));
        drop(kept);
    }
    Ok(())
}
async fn many() -> R {
    let addr = serve().await?;
    let clients: Vec<_> = (0..50).map(|i| tokio::spawn(client(addr, i, 20_000))).collect();
    for c in clients { c.await??; }
    Ok(())
}
/// Nothing arrives: the read is dropped, and the socket still works afterwards.
async fn cancel() -> R {
    let mut s = TcpStream::connect(serve().await?).await?;
    let mut b = [0; 4];
    need!(timeout(Duration::from_millis(100), s.read(&mut b)).await.is_err());
    s.write_all(b"ping").await?;
    s.read_exact(&mut b).await?;
    need!(&b == b"ping");
    Ok(())
}
async fn soerror() -> R { soerror::soerror() }
async fn refused() -> R {
    let l = TcpListener::bind("127.0.0.1:0").await?;
    let addr = l.local_addr()?;
    drop(l);
    need!(TcpStream::connect(addr).await.is_err());
    Ok(())
}
async fn udp() -> R {
    let (a, b) = (UdpSocket::bind("127.0.0.1:0").await?, UdpSocket::bind("127.0.0.1:0").await?);
    a.send_to(b"hello", b.local_addr()?).await?;
    let mut v = [0; 16];
    let (n, from) = b.recv_from(&mut v).await?;
    need!(&v[..n] == b"hello" && from == a.local_addr()?);
    Ok(())
}
async fn lookup() -> R { need!(tokio::net::lookup_host("localhost:80").await?.next().is_some()); Ok(()) }

async fn selects() -> R { tokio::task::spawn_blocking(poll::selects).await? }
async fn races() -> R { tokio::task::spawn_blocking(poll::races).await? }
async fn modes() -> R { tokio::task::spawn_blocking(modes::modes).await? }

#[link(name = "kernel32")]
extern "system" { fn OutputDebugStringA(s: *const u8); }
fn say(s: &str) {
    println!("{s}");
    let line = format!("{s}\n\0");
    // SAFETY: the string ends in a NUL and outlives the call.
    unsafe { OutputDebugStringA(line.as_ptr()) }
}

fn main() {
    let rt = match tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build() {
        Ok(rt) => rt,
        Err(e) => { say(&format!("[TOKIOECHO] FAIL runtime: {e}")); say("[TOKIOECHO] done FAIL"); std::process::exit(1) }
    };
    let mut failed = 0;
    macro_rules! check { ($($f:ident)*) => { $(
        say(concat!("[TOKIOECHO] ", stringify!($f), " ..."));
        let start = Instant::now();
        let r = rt.block_on(async { match timeout(Duration::from_secs(120), tokio::spawn($f())).await {
            Ok(Ok(r)) => r, Ok(Err(e)) => Err(e.into()), Err(_) => Err("no end after 120 s".into()) } });
        match r {
            Ok(()) => say(&format!("[TOKIOECHO] {} ok, {} ms", stringify!($f), start.elapsed().as_millis())),
            Err(e) => { failed += 1; say(&format!("[TOKIOECHO] FAIL {}: {e}", stringify!($f))) }
        }
    )* } }
    check!(timers echo full leave large many cancel refused soerror udp lookup modes selects races);
    say(&if failed == 0 { "[TOKIOECHO] done PASS".to_string() } else { format!("[TOKIOECHO] done FAIL, {failed} failed") });
    std::process::exit((failed != 0) as i32)
}
