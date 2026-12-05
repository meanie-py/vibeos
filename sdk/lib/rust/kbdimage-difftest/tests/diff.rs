//! kbdimage differential harness: the genuine kbdlayout.c loader (kbdref.c, built by build.rs)
//! vs the shipping win32k-rust/src/kbdimage.rs (compiled unmodified via #[path]) on real layout
//! DLLs that build.rs links from dll/keyboard. Args (optional): DLL paths instead of the fixtures.
//! Env: MUTANTS=<n> random mutants per stage (default 300), DIAG=1 prints each Rust ERR's format,
//! ROOT=<hex> rebases one root and reports it.
//!   1. KbdBuildImage on the file and on seeded header/body mutations: null-ness, cbImage, info, bytes.
//!   2. KbdRebaseTables at EVERY pointer-aligned candidate root in .data (each a fresh copy):
//!      verdict + resulting buffer, with in-buffer pointers normalised to (offset | tag).
//!   3. For each accepted root: mutated .data copies (1-4 random byte flips) rebased at that root.
#![allow(non_snake_case, non_camel_case_types, dead_code, unused_variables, unused_mut, non_upper_case_globals)]
macro_rules! ERR { ($f:literal $(, $a:expr)* $(,)?) => { if std::env::var_os("DIAG").is_some() { eprint!("  ERR: {}", $f); } }; }
#[path = "../../win32k-rust/src/kbdimage.rs"]
mod kbdimage;
use kbdimage::*;
use win32k_sys::win32k::{KBDTABLES, PKBDTABLES, PKBDNLSTABLES};
use std::ffi::c_void;

extern "C" {
    fn c_build(raw: *mut c_void, cb: usize, pcb: *mut u32, info: *mut KBDIMAGE_INFO) -> *mut c_void;
    fn c_rebase(img: *mut u8, info: *const KBDIMAGE_INFO, off_tbl: u32, off_nls: u32) -> i32;
    fn free(p: *mut c_void);
    fn c_range(info: *const KBDIMAGE_INFO, off: usize, cb: usize) -> i32;
}
const W: usize = core::mem::size_of::<usize>();

struct Rng(u64);
impl Rng { fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } }

/// .data of a PE file, as KbdBuildImage would take it (for DLLs of another machine type with the
/// same pointer width, e.g. arm64 on an x86_64 host, whose build step both sides reject).
fn take_data(f: &[u8]) -> Option<(Vec<u8>, KBDIMAGE_INFO)> {
    let rd16 = |o: usize| u16::from_le_bytes([f[o], f[o + 1]]) as usize;
    let rd32 = |o: usize| u32::from_le_bytes(f[o..o + 4].try_into().unwrap()) as usize;
    let nt = rd32(0x3c); let nsec = rd16(nt + 6); let opt = rd16(nt + 20);
    let magic = rd16(nt + 24);
    let base = if magic == 0x20b { u64::from_le_bytes(f[nt + 48..nt + 56].try_into().unwrap()) as usize } else { rd32(nt + 52) };
    let sec = nt + 24 + opt;
    for i in 0..nsec {
        let s = sec + i * 40;
        if &f[s..s + 8] == b".data\0\0\0" {
            let vs = rd32(s + 8); let va = rd32(s + 12); let srd = rd32(s + 16); let prd = rd32(s + 20);
            let cbv = if vs != 0 { vs } else { srd };
            let mut v = vec![0u8; cbv]; let n = srd.min(cbv); v[..n].copy_from_slice(&f[prd..prd + n]);
            return Some((v, KBDIMAGE_INFO { ImageBase: base, offData: va as u32, cbData: cbv as u32 }));
        }
    }
    None
}

fn normalise(buf: &[u8], base: usize) -> Vec<u8> {
    let mut out = buf.to_vec();
    let mut i = 0;
    while i + W <= buf.len() {
        let v = usize::from_le_bytes(buf[i..i + W].try_into().unwrap());
        if v >= base && v < base + buf.len() {
            let n = ((v - base) | (1usize << (W * 8 - 2))).to_le_bytes();
            out[i..i + W].copy_from_slice(&n);
        }
        i += W;
    }
    out
}

/// One rebase on fresh copies, both sides. Returns (accepted?, mismatch description).
unsafe fn rebase_pair(data: &[u8], info: &KBDIMAGE_INFO, off: usize, nls: usize) -> (bool, Option<String>) {
    let mut c = data.to_vec(); let mut r = data.to_vec();
    let cv = c_rebase(c.as_mut_ptr(), info, off as u32, nls as u32) != 0;
    let pn = if nls != 0 { r.as_mut_ptr().add(nls) as PKBDNLSTABLES } else { core::ptr::null_mut() };
    let rv = KbdRebaseTables(r.as_mut_ptr(), info, r.as_mut_ptr().add(off) as PKBDTABLES, pn);
    if cv != rv { return (cv, Some(format!("verdict C={} Rust={} at root 0x{:x} nls 0x{:x}", cv, rv, off, nls))); }
    let (nc, nr) = (normalise(&c, c.as_ptr() as usize), normalise(&r, r.as_ptr() as usize));
    if nc != nr {
        let at = nc.iter().zip(&nr).position(|(a, b)| a != b).unwrap();
        return (cv, Some(format!("buffer differs at +0x{:x} (root 0x{:x}, verdict {})", at, off, cv)));
    }
    (cv, None)
}

unsafe fn build_pair(f: &mut [u8]) -> Option<String> {
    let (mut cc, mut rc) = (0u32, 0u32);
    let mut ci = KBDIMAGE_INFO::default(); let mut ri = KBDIMAGE_INFO::default();
    let cp = c_build(f.as_mut_ptr() as _, f.len(), &mut cc, &mut ci);
    let rp = KbdBuildImage(f.as_mut_ptr() as _, f.len(), &mut rc, &mut ri);
    let res = if cp.is_null() != rp.is_null() || cc != rc || ci.ImageBase != ri.ImageBase || ci.offData != ri.offData || ci.cbData != ri.cbData {
        Some(format!("build: C ok={} cb={} off={:x} | Rust ok={} cb={} off={:x}", !cp.is_null(), cc, ci.offData, !rp.is_null(), rc, ri.offData))
    } else if !cp.is_null() && std::slice::from_raw_parts(cp as *const u8, cc as usize) != std::slice::from_raw_parts(rp as *const u8, rc as usize) {
        Some("build: image bytes differ".into())
    } else { None };
    if !cp.is_null() { free(cp) } if !rp.is_null() { KbdUnloadImage(rp) }
    res
}

fn main() {
    let mut bad = 0usize; let mut rng = Rng(0x6b62_6469_6d67);
    let mutants: usize = std::env::var("MUTANTS").ok().and_then(|s| s.parse().ok()).unwrap_or(300);
    let paths: Vec<String> = {
        let args: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with('-')).collect();
        if !args.is_empty() { args } else {
            let mut v: Vec<String> = std::fs::read_dir(env!("KBDIMAGE_FIXTURES")).unwrap()
                .map(|e| e.unwrap().path().display().to_string()).filter(|p| p.ends_with(".dll")).collect();
            v.sort();
            v
        }
    };
    let mut graded = 0usize;
    let mut accepted_files = 0usize;
    if let Ok(r) = std::env::var("ROOT") {
        let root = usize::from_str_radix(r.trim_start_matches("0x"), 16).unwrap();
        for path in &paths { unsafe {
            let (data, info) = take_data(&std::fs::read(&path).unwrap()).unwrap();
            let (ok, e) = rebase_pair(&data, &info, root, 0);
            println!("{path} root 0x{root:x}: accepted={ok} {}", e.unwrap_or_default());
        } }
        return;
    }
    for path in &paths {
        let file = std::fs::read(path).unwrap();
        let mut fails = Vec::new();
        unsafe {
            // 1. build, original + header/body mutations
            if let Some(e) = build_pair(&mut file.clone()) { fails.push(format!("original {e}")); }
            for _ in 0..mutants {
                let mut m = file.clone();
                for _ in 0..1 + rng.next() % 4 {
                    let at = if rng.next() % 2 == 0 { (rng.next() as usize) % 0x400.min(m.len()) } else { (rng.next() as usize) % m.len() };
                    m[at] ^= 1 << (rng.next() % 8);
                }
                if let Some(e) = build_pair(&mut m) { fails.push(format!("mutant {e}")); }
            }
            // 2. every candidate root
            let Some((data, info)) = take_data(&file) else { println!("{path}: no .data"); continue };
            let mut accepted = Vec::new(); let mut cands = 0;
            let mut off = 0; while off + core::mem::size_of::<KBDTABLES>() <= data.len() {
                cands += 1;
                let (ok, e) = rebase_pair(&data, &info, off, 0);
                if let Some(e) = e { fails.push(e) } else if ok { accepted.push(off) }
                off += W;
            }
            // 2b. byte sweep: every .data byte, at every accepted root, set to each boundary value
            const VALS: [u8; 12] = [0, 1, 2, 3, 4, 9, 10, 11, 0x0F, 0x7F, 0x80, 0xFF];
            let mut swept = 0;
            for &root in &accepted {
                for at in 0..data.len() {
                    for &v in &VALS {
                        if data[at] == v { continue }
                        let mut m = data.clone(); m[at] = v; swept += 1;
                        if let (_, Some(e)) = rebase_pair(&m, &info, root, 0) { fails.push(format!("sweep [+0x{at:x}]=0x{v:x}: {e}")); }
                    }
                }
            }
            // 2b'. pointer retarget: every in-.data pointer slot aimed at every pointer-aligned offset
            // (overlapping tables, names into non-string data, tables into each other)
            let mut retargets = 0;
            let inptr = |v: usize| v >= info.ImageBase + info.offData as usize && v < info.ImageBase + (info.offData + info.cbData) as usize;
            for &root in &accepted {
                let slots: Vec<usize> = (0..data.len() / W).map(|i| i * W)
                    .filter(|&o| inptr(usize::from_le_bytes(data[o..o + W].try_into().unwrap()))).collect();
                for &slot in &slots {
                    let mut t = 0; while t < data.len() {
                        let mut m = data.clone();
                        m[slot..slot + W].copy_from_slice(&(info.ImageBase + info.offData as usize + t).to_le_bytes());
                        retargets += 1;
                        if let (_, Some(e)) = rebase_pair(&m, &info, root, 0) { fails.push(format!("retarget [+0x{slot:x}]->+0x{t:x}: {e}")); }
                        t += W;
                    }
                }
            }
            print!("[retarget {retargets}] ");
            // 2c. KbdIsRangeInData, scalar, around this file's .data bounds
            let mut ranges = 0;
            let pts = |b: usize| [0usize, 1, b.wrapping_sub(1), b, b + 1, usize::MAX, usize::MAX - 1];
            for &off in pts(info.offData as usize).iter().chain(pts((info.offData + info.cbData) as usize).iter()) {
                for &cb in pts(info.cbData as usize).iter().chain([0usize, 1, 8].iter()) {
                    ranges += 1;
                    let c = c_range(&info, off, cb) != 0; let r = KbdIsRangeInData(&info, off, cb);
                    if c != r { fails.push(format!("KbdIsRangeInData(off 0x{off:x}, cb 0x{cb:x}): C={c} Rust={r}")); }
                }
            }
            eprint!("");
            let _ = (swept, ranges);
            print!("[sweep {swept}, range {ranges}] ");
            // 3. mutate .data around each accepted root
            let mut mruns = 0;
            for &root in &accepted {
                for _ in 0..mutants {
                    let mut m = data.clone();
                    for _ in 0..1 + rng.next() % 4 { let at = (rng.next() as usize) % m.len(); m[at] ^= 1 << (rng.next() % 8); }
                    mruns += 1;
                    if let (_, Some(e)) = rebase_pair(&m, &info, root, 0) { fails.push(format!("data-mutant {e}")); }
                }
            }
            graded += 1 + mutants + cands + swept + retargets + ranges + mruns;
            if !accepted.is_empty() { accepted_files += 1; }
            println!("{}: {} roots tried, {} accepted {:x?}, {} mutated rebases, {} build mutants: {}",
                path.rsplit('/').next().unwrap(), cands, accepted.len(), accepted, mruns, mutants,
                if fails.is_empty() { "AGREE".to_string() } else { format!("{} MISMATCH", fails.len()) });
            for f in fails.iter().take(5) { println!("    {f}"); }
            bad += fails.len();
        }
    }
    // A run that accepted no image at all grades only rejection paths: treat it as broken
    // fixtures, not a pass (the sweep and retarget stages need an accepted root).
    if accepted_files == 0 {
        println!("kbdimage-difftest: no fixture was accepted by either side; the fixtures are broken");
        std::process::exit(1);
    }
    println!("kbdimage-difftest: Rust == genuine kbdlayout.c loader ({} images, {} with an accepted root)", paths.len(), accepted_files);
    if bad == 0 {
        println!("\ndifftest result: ok. {graded} passed; 0 failed");
        std::process::exit(0);
    }
    println!("\ndifftest result: FAILED. {} passed; {bad} failed", graded.saturating_sub(bad));
    std::process::exit(1);
}
