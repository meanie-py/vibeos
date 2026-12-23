//! The guest's half of a hook chain: `CallNextHookEx`.
//!
//! user32 passes the chain on in one of two ways. For most hooks it calls
//! `NtUserCallNextHookEx` with the lParam its own hook procedure got. For the
//! WH_CALLWNDPROC(RET) hooks it calls `NtUserMessageCall` with the message itself, after
//! leaving "sent by this thread" and the message's result in its CLIENTINFO. Either way
//! win32k reads host-layout structs and the 64-bit TEB's CLIENTINFO, so both are widened
//! here.

use super::wow64_cb_automarshal::*;
use super::wow64_hookcb::{lparam_layout, HCBT_CREATEWND, WH_CBT, WH_GETMESSAGE};

/// `CBT_CREATEWND`: { LPCREATESTRUCT lpcs; HWND hwndInsertAfter }.
const CBT_CREATEWND64: usize = 16;

/// CREATESTRUCT's lpszName and lpszClass. The generated layout keeps the kernel's own
/// pointers on the way up; here there are none to keep, so the guest's are used.
const CS_STRINGS: [(usize, usize); 2] = [(36, 56), (40, 64)];

/// The largest payload [`widen_cwp`] writes: NCCALCSIZE_PARAMS and its WINDOWPOS, 56 + 40.
pub const CWP64_MAX: usize = 96;

/// 8-aligned storage for a host struct.
#[repr(C, align(8))]
pub struct HostBytes<const N: usize>(pub [u8; N]);

/// # Safety
/// The guest's `n` bytes at `p` are readable, and not written while the slice is in use.
unsafe fn guest<'a>(p: u32, n: usize) -> &'a [u8] {
    // SAFETY: the caller's contract.
    unsafe { core::slice::from_raw_parts(p as usize as *const u8, n) }
}

/// # Safety
/// As [`guest`], and writable.
unsafe fn guest_mut<'a>(p: u32, n: usize) -> &'a mut [u8] {
    // SAFETY: the caller's contract.
    unsafe { core::slice::from_raw_parts_mut(p as usize as *mut u8, n) }
}

fn widen_createstruct(s32: &[u8], d64: &mut [u8]) -> Option<()> {
    cb_up(&WOW64_CB_LAYOUT_tagCREATESTRUCTW, s32, d64)?;
    for (o32, o64) in CS_STRINGS {
        let p = u32::from_le_bytes(s32.get(o32..o32 + 4)?.try_into().ok()?);
        d64.get_mut(o64..o64 + 8)?.copy_from_slice(&(p as u64).to_le_bytes());
    }
    Some(())
}

/// `NtUserCallNextHookEx` for a hook of type `hook`. `call` gets the host's lParam.
/// `Err` when the hook's struct has no layout: nothing was called.
///
/// # Safety
/// `lparam` is what the guest passed: 0, a value, or a pointer to the hook's struct.
pub unsafe fn call_next(hook: i32, code: i32, lparam: u32, call: impl FnOnce(i64) -> i32) -> Result<i32, &'static [u8]> {
    let layout = lparam_layout(hook, code)?;
    let Some(l) = layout.filter(|_| lparam != 0) else {
        return Ok(call(lparam as i32 as i64));
    };
    const SHORT: &[u8] = b"struct shorter than its layout\0";
    if (hook, code) == (WH_CBT, HCBT_CREATEWND) {
        // The callback's layout packs the CREATESTRUCT itself; the API's points at it.
        // SAFETY: lparam points at the guest's CBT_CREATEWND.
        let cbt = unsafe { guest(lparam, 8) };
        let cs32 = u32::from_le_bytes([cbt[0], cbt[1], cbt[2], cbt[3]]);
        let after32 = i32::from_le_bytes([cbt[4], cbt[5], cbt[6], cbt[7]]);
        if cs32 == 0 {
            return Err(b"CBT_CREATEWND without a CREATESTRUCT\0");
        }
        let cs_layout = &WOW64_CB_LAYOUT_tagCREATESTRUCTW;
        let mut cs = HostBytes([0; 80]);
        // SAFETY: its lpcs points at the guest's CREATESTRUCT.
        widen_createstruct(unsafe { guest(cs32, cs_layout.size32) }, &mut cs.0).ok_or(SHORT)?;
        let mut host = HostBytes([0; CBT_CREATEWND64]);
        host.0[..8].copy_from_slice(&(cs.0.as_mut_ptr() as u64).to_le_bytes());
        host.0[8..].copy_from_slice(&(after32 as i64).to_le_bytes());
        let ret = call(host.0.as_mut_ptr() as i64);
        // The next hook may have moved the window.
        // SAFETY: the same two structs, which the hook's caller owns until this returns.
        unsafe {
            cb_down(cs_layout, &cs.0, guest_mut(cs32, cs_layout.size32)).ok_or(SHORT)?;
            guest_mut(lparam, 8)[4..].copy_from_slice(&host.0[8..12]);
        }
        return Ok(ret);
    }
    // 48 is MSG, the largest; win32k reads a MOUSEHOOKSTRUCTEX (40) where the guest has a
    // MOUSEHOOKSTRUCT, so the rest of the buffer must be there, and zero.
    let mut host = HostBytes([0; 48]);
    // SAFETY: lparam points at the struct for this type of hook.
    cb_up(l, unsafe { guest(lparam, l.size32) }, &mut host.0).ok_or(SHORT)?;
    let ret = call(host.0.as_mut_ptr() as i64);
    if hook == WH_GETMESSAGE {
        // SAFETY: the same MSG.
        cb_down(l, &host.0, unsafe { guest_mut(lparam, l.size32) }).ok_or(SHORT)?;
    }
    Ok(ret)
}

/// The payloads of a WH_CALLWNDPROC(RET) message that the generated message table leaves
/// out because they hold pointers. `true` when `out` holds the host's struct.
///
/// # Safety
/// `lparam` is 0 or points at the guest's struct for `msg`; `out` stays put while in use.
pub unsafe fn widen_cwp(msg: u32, wparam: u32, lparam: u32, out: &mut HostBytes<CWP64_MAX>) -> bool {
    match msg {
        0x0001 | 0x0081 if lparam != 0 => {
            // SAFETY: lparam points at the guest's CREATESTRUCT.
            let s = unsafe { guest(lparam, WOW64_CB_LAYOUT_tagCREATESTRUCTW.size32) };
            widen_createstruct(s, &mut out.0).is_some()
        }
        0x0083 if wparam != 0 && lparam != 0 => {
            let (n, w) = (&WOW64_CB_LAYOUT_tagNCCALCSIZE_PARAMS, &WOW64_CB_LAYOUT__WINDOWPOS);
            // SAFETY: with wParam set, lparam points at the guest's NCCALCSIZE_PARAMS.
            let s = unsafe { guest(lparam, n.size32) };
            let pos32 = u32::from_le_bytes([s[48], s[49], s[50], s[51]]);
            if cb_up(n, s, &mut out.0).is_none() {
                return false;
            }
            if pos32 == 0 {
                return true;
            }
            let pos64 = out.0[n.size64..].as_mut_ptr() as u64;
            out.0[48..56].copy_from_slice(&pos64.to_le_bytes());
            // SAFETY: its lppos points at the guest's WINDOWPOS.
            cb_up(w, unsafe { guest(pos32, w.size32) }, &mut out.0[n.size64..]).is_some()
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    const WH_KEYBOARD: i32 = 2;
    const WH_JOURNALRECORD: i32 = 0;

    /// Guest pointers are 32 bits, so the test's guest structs live in a low mapping.
    fn low(bytes: &[u32]) -> u32 {
        extern "C" {
            fn mmap(a: *mut u8, n: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8;
        }
        const MAP_32BIT_PRIVATE_ANON: i32 = 0x40 | 0x02 | 0x20;
        unsafe {
            let p = mmap(core::ptr::null_mut(), 4096, 3, MAP_32BIT_PRIVATE_ANON, -1, 0);
            assert!((p as usize) < 1 << 32);
            core::slice::from_raw_parts_mut(p as *mut u32, bytes.len()).copy_from_slice(bytes);
            p as usize as u32
        }
    }

    unsafe fn at<T: Copy>(p: i64, o: usize) -> T {
        // SAFETY: the test points it at its own structs.
        unsafe { ((p as usize + o) as *const T).read_unaligned() }
    }

    #[test]
    fn plain_values_and_null_go_through_as_they_are() {
        unsafe {
            let seen = |hook, lp| {
                let mut got = 0;
                assert_eq!(call_next(hook, 0, lp, |l| { got = l; 7 }), Ok(7));
                got
            };
            assert_eq!(seen(WH_KEYBOARD, 0xC01E_0001), 0xC01E_0001u32 as i32 as i64);
            assert_eq!(seen(WH_GETMESSAGE, 0), 0);
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[cfg_attr(miri, ignore)] // needs a real mapping below 4 GiB
    #[test]
    fn a_getmessage_hooks_message_is_widened_and_its_changes_come_back() {
        let g = low(&[0xFFFF_FFFF, 0x0400, 0x8000_0001, 0xFFFF_FFFE, 99, 5, 6]);
        unsafe {
            let r = call_next(WH_GETMESSAGE, 0, g, |l| {
                assert_eq!(at::<i64>(l, 0), -1); // HWND_TOPMOST-like handles sign-extend
                assert_eq!(at::<u32>(l, 8), 0x0400);
                assert_eq!(at::<u64>(l, 16), 0x8000_0001);
                assert_eq!(at::<i64>(l, 24), -2);
                assert_eq!((at::<u32>(l, 32), at::<i32>(l, 36), at::<i32>(l, 40)), (99, 5, 6));
                (l as *mut u32).add(2).write(0x0401);
                1
            });
            assert_eq!(r, Ok(1));
            assert_eq!(at::<u32>(g as i64, 4), 0x0401);
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[cfg_attr(miri, ignore)] // needs a real mapping below 4 GiB
    #[test]
    fn a_cbt_create_is_rebuilt_with_its_pointer_and_its_position_comes_back() {
        // lpCreateParams, hInstance, hMenu, hwndParent, cy, cx, y, x, style, name, class, ex
        let cs = low(&[1, 2, 3, 4, 50, 60, 70, 80, 0x1000_0000, 0x9000_0000, 0xC001, 8]);
        let cbt = low(&[cs, 0xFFFF_FFFF]);
        unsafe {
            let r = call_next(WH_CBT, HCBT_CREATEWND, cbt, |l| {
                assert_eq!(at::<i64>(l, 8), -1);
                let host = at::<i64>(l, 0);
                assert_eq!(at::<u64>(host, 24), 4); // hwndParent
                assert_eq!(at::<[i32; 4]>(host, 32), [50, 60, 70, 80]);
                assert_eq!((at::<u64>(host, 56), at::<u64>(host, 64)), (0x9000_0000, 0xC001));
                (host as *mut i32).add(11).write(81);
                0
            });
            assert_eq!(r, Ok(0));
            assert_eq!(at::<[u32; 4]>(cs as i64, 28), [81, 0x1000_0000, 0x9000_0000, 0xC001]);
            assert_eq!(at::<[u32; 2]>(cbt as i64, 0), [cs, 0xFFFF_FFFF]);
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[cfg_attr(miri, ignore)] // needs a real mapping below 4 GiB
    #[test]
    fn nccalcsize_points_at_a_widened_windowpos() {
        let pos = low(&[0x10010, 0xFFFF_FFFF, 1, 2, 3, 4, 0x37]);
        let mut p = [0u32; 13];
        p[11] = 12;
        p[12] = pos;
        let mut out = HostBytes([0; CWP64_MAX]);
        unsafe {
            assert!(widen_cwp(0x0083, 1, low(&p), &mut out));
            let base = out.0.as_ptr() as i64;
            assert_eq!(at::<u32>(base, 44), 12);
            assert_eq!(at::<i64>(base, 48), base + 56);
            assert_eq!(at::<i64>(base, 56 + 8), -1);
            assert_eq!(at::<[u32; 5]>(base, 56 + 16), [1, 2, 3, 4, 0x37]);
            // wParam 0 is a plain RECT, the same at both widths.
            assert!(!widen_cwp(0x0083, 0, low(&p), &mut out));
        }
    }

    #[test]
    fn a_hook_with_no_layout_is_refused_and_not_called() {
        unsafe { assert!(call_next(WH_JOURNALRECORD, 0, 0x1000, |_| panic!("called")).is_err()) }
    }
}
