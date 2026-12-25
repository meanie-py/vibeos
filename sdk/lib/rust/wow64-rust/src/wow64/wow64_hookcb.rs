//! win32k callbacks 4, USER32_CALLBACK_HOOKPROC, and 5, EVENTPROC, for a 32-bit guest.
//!
//! win32k packs a hook call as a HOOKPROC_CALLBACK_ARGUMENTS header (1096 bytes on the
//! host, 1064 in the guest: 512 WCHARs of module name) followed by the hook's lParam
//! struct, whose offset from the header it stores in lParam (co_IntCallHookProc). The
//! WH_CALLWNDPROC(RET) hooks instead embed a CWPSTRUCT/CWPRETSTRUCT and the message's
//! lParam payload (CWP_Struct, CWPR_Struct). Guest user32 runs the hook and returns the
//! whole block; win32k reads back Result, and for some hooks the struct (CBT_CREATEWND's
//! position, MOVESIZE's rect, GETMESSAGE's MSG).
//!
//! Field offsets and widths are not written here: they are the generated `CbLayout`
//! tables (tools/codegen marshal gen-callback, from clang record layouts at both widths).
//! This file is safe code over byte slices.

use super::wow64_cb_automarshal::*;

const WH_MSGFILTER: i32 = -1;
const WH_KEYBOARD: i32 = 2;
pub const WH_GETMESSAGE: i32 = 3;
const WH_CALLWNDPROC: i32 = 4;
pub const WH_CBT: i32 = 5;
const WH_SYSMSGFILTER: i32 = 6;
const WH_MOUSE: i32 = 7;
const WH_SHELL: i32 = 10;
const WH_FOREGROUNDIDLE: i32 = 11;
const WH_CALLWNDPROCRET: i32 = 12;
const WH_KEYBOARD_LL: i32 = 13;
const WH_MOUSE_LL: i32 = 14;

const HCBT_MOVESIZE: i32 = 0;
pub const HCBT_CREATEWND: i32 = 3;
const HCBT_ACTIVATE: i32 = 5;
const HCBT_CLICKSKIPPED: i32 = 6;

/// The header. Offsets used by name below; they are the table's (HookId 0, Code 4,
/// lParam 16/12, Result 56/32, lParamSize 64/36).
static HDR: &CbLayout = &WOW64_CB_LAYOUT__HOOKPROC_CALLBACK_ARGUMENTS;
const LPARAM32: usize = 12;
const RESULT32: usize = 32;
const RESULT64: usize = 56;
const LPARAMSIZE32: usize = 36;
const LPARAMSIZE64: usize = 64;

/// RECTL: four LONGs, the same at both widths (HCBT_MOVESIZE).
static RECTL: CbLayout = CbLayout {
    size32: 16,
    size64: 16,
    fields: &[CbField { o32: 0, o64: 0, kind: CbKind::Copy(16) }],
};

/// CWP_Struct / CWPR_Struct end in `PBYTE Extra[4]`, where the payload starts.
const CWP_EXTRA32: usize = 4 * 4;

/// The largest 32-bit block built on the host stack. A bigger one (a WM_GETTEXT hook
/// on a long buffer) fails loud.
pub const HOOK_ARGS32_MAX: usize = 4096;

fn rd_u32(s: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(s.get(o..o + 4)?.try_into().ok()?))
}

fn rd_u64(s: &[u8], o: usize) -> Option<u64> {
    Some(u64::from_le_bytes(s.get(o..o + 8)?.try_into().ok()?))
}

fn wr_u32(d: &mut [u8], o: usize, v: u32) -> Option<()> {
    d.get_mut(o..o + 4)?.copy_from_slice(&v.to_le_bytes());
    Some(())
}

type Why = &'static [u8];

/// The struct a hook's lParam points at, if any: Ok(None) for hooks whose lParam is a
/// plain value, Err for hook types win32k does not call back for.
pub fn lparam_layout(hook: i32, code: i32) -> Result<Option<&'static CbLayout>, Why> {
    Ok(match hook {
        WH_CBT => match code {
            HCBT_CREATEWND => Some(&WOW64_CB_LAYOUT__HOOKPROC_CBT_CREATEWND_EXTRA_ARGUMENTS),
            HCBT_CLICKSKIPPED => Some(&WOW64_CB_LAYOUT_tagMOUSEHOOKSTRUCT),
            HCBT_MOVESIZE => Some(&RECTL),
            HCBT_ACTIVATE => Some(&WOW64_CB_LAYOUT_tagCBTACTIVATESTRUCT),
            _ => None,
        },
        WH_KEYBOARD_LL => Some(&WOW64_CB_LAYOUT_tagKBDLLHOOKSTRUCT),
        WH_MOUSE_LL => Some(&WOW64_CB_LAYOUT_tagMSLLHOOKSTRUCT),
        WH_MOUSE => Some(&WOW64_CB_LAYOUT_tagMOUSEHOOKSTRUCT),
        WH_MSGFILTER | WH_SYSMSGFILTER | WH_GETMESSAGE => Some(&WOW64_CB_LAYOUT_tagMSG),
        WH_KEYBOARD | WH_SHELL | WH_FOREGROUNDIDLE => None,
        _ => return Err(b"hook type has no 64->32 layout\0"),
    })
}

/// A message's lParam payload as win32k packs it for a CWP hook (lParamMemorySize), 64 ->
/// 32. Returns the 32-bit length.
fn narrow_msg_payload(msg: u32, wparam: u64, p64: &[u8], out: &mut [u8]) -> Result<usize, Why> {
    const SHORT: Why = b"CWP payload shorter than its struct\0";
    if p64.is_empty() {
        return Ok(0);
    }
    let one = |l: &CbLayout, out: &mut [u8]| cb_down(l, p64, out).map(|_| l.size32).ok_or(SHORT);
    match msg {
        0x0001 | 0x0081 => one(&WOW64_CB_LAYOUT_tagCREATESTRUCTW, out), // WM_CREATE, WM_NCCREATE
        0x0046 | 0x0047 => one(&WOW64_CB_LAYOUT__WINDOWPOS, out), // WM_WINDOWPOSCHANGING/ED
        0x002B => one(&WOW64_CB_LAYOUT_tagDRAWITEMSTRUCT, out),
        0x002C => one(&WOW64_CB_LAYOUT_tagMEASUREITEMSTRUCT, out),
        0x0053 => one(&WOW64_CB_LAYOUT_tagHELPINFO, out),
        0x0213 => one(&WOW64_CB_LAYOUT_tagMDINEXTMENU, out),
        0x0083 if wparam != 0 => {
            // WM_NCCALCSIZE: NCCALCSIZE_PARAMS with its WINDOWPOS packed right after it.
            let (n, w) = (&WOW64_CB_LAYOUT_tagNCCALCSIZE_PARAMS, &WOW64_CB_LAYOUT__WINDOWPOS);
            one(n, out)?;
            let tail = out.get_mut(n.size32..).ok_or(SHORT)?;
            cb_down(w, p64.get(n.size64..).ok_or(SHORT)?, tail).ok_or(SHORT)?;
            Ok(n.size32 + w.size32)
        }
        0x004A => {
            // WM_COPYDATA: COPYDATASTRUCT, then cbData bytes.
            let c = &WOW64_CB_LAYOUT_tagCOPYDATASTRUCT;
            one(c, out)?;
            let data = p64.get(c.size64..).ok_or(SHORT)?;
            out.get_mut(c.size32..c.size32 + data.len()).ok_or(SHORT)?.copy_from_slice(data);
            Ok(c.size32 + data.len())
        }
        // The same at both widths: strings, MINMAXINFO, STYLESTRUCT, RECT, raw bytes.
        0x000C | 0x000D | 0x001A | 0x0024 | 0x0049 | 0x007C | 0x007D | 0x0083 | 0x0214
        | 0x0216 => {
            out.get_mut(..p64.len()).ok_or(SHORT)?.copy_from_slice(p64);
            Ok(p64.len())
        }
        _ => Err(b"CWP message payload has no 64->32 layout\0"),
    }
}

/// WH_CALLWNDPROC(RET): header, CWPSTRUCT or CWPRETSTRUCT, Extra[4], the payload.
fn narrow_cwp(a64: &[u8], out: &mut [u8], l: &CbLayout, wparam64: usize, msg64: usize) -> Result<usize, Why> {
    const SHORT: Why = b"CWP block shorter than its header\0";
    let (b64, b32) = (HDR.size64, HDR.size32);
    cb_down(l, a64.get(b64..).ok_or(SHORT)?, out.get_mut(b32..).ok_or(SHORT)?).ok_or(SHORT)?;
    let (e64, e32) = (b64 + l.size64, b32 + l.size32);
    let lps = rd_u32(a64, LPARAMSIZE64).ok_or(SHORT)? as usize;
    let payload = a64.get(e64..e64 + lps).ok_or(SHORT)?;
    let msg = rd_u32(a64, b64 + msg64).ok_or(SHORT)?;
    let wparam = rd_u64(a64, b64 + wparam64).ok_or(SHORT)?;
    let n32 = narrow_msg_payload(msg, wparam, payload, out.get_mut(e32..).ok_or(SHORT)?)?;
    wr_u32(out, LPARAMSIZE32, n32 as u32).ok_or(SHORT)?;
    Ok(e32 + CWP_EXTRA32 + n32)
}

/// The kernel's 64-bit hook block -> the guest's 32-bit one in `out`. Returns its length.
pub fn narrow_hook_args(a64: &[u8], out: &mut [u8]) -> Result<usize, Why> {
    const SHORT: Why = b"block shorter than its header\0";
    cb_down(HDR, a64, out).ok_or(SHORT)?;
    let hook = rd_u32(a64, 0).ok_or(SHORT)? as i32;
    let code = rd_u32(a64, 4).ok_or(SHORT)? as i32;
    match hook {
        // CWPSTRUCT: lParam 0, wParam 8, message 16. CWPRETSTRUCT: lResult 0, lParam 8,
        // wParam 16, message 24.
        WH_CALLWNDPROC => narrow_cwp(a64, out, &WOW64_CB_LAYOUT_tagCWPSTRUCT, 8, 16),
        WH_CALLWNDPROCRET => narrow_cwp(a64, out, &WOW64_CB_LAYOUT_tagCWPRETSTRUCT, 16, 24),
        _ => match lparam_layout(hook, code)? {
            None => Ok(HDR.size32),
            Some(l) => {
                let s = a64.get(HDR.size64..).ok_or(SHORT)?;
                let d = out.get_mut(HDR.size32..).ok_or(SHORT)?;
                cb_down(l, s, d).ok_or(b"lParam struct shorter than its layout\0" as Why)?;
                // lParam is the struct's offset from the header, which is narrower here.
                wr_u32(out, LPARAM32, HDR.size32 as u32).ok_or(SHORT)?;
                Ok(HDR.size32 + l.size32)
            }
        },
    }
}

/// win32k callback 5, USER32_CALLBACK_EVENTPROC (a SetWinEventHook procedure): one fixed
/// struct, and user32 returns nothing. Returns the 32-bit length.
pub fn narrow_event_args(a64: &[u8], out: &mut [u8]) -> Result<usize, Why> {
    let l = &WOW64_CB_LAYOUT__EVENTPROC_CALLBACK_ARGUMENTS;
    cb_down(l, a64, out).map(|_| l.size32).ok_or(b"block shorter than its layout\0")
}

/// Builds the guest block in this function's own frame (it is too big for the callback
/// frame's Buf64, and only hooks should pay for it) and hands it to `enter`, which copies
/// it onto the guest stack.
#[inline(never)]
pub fn with_hook_args32(a64: &[u8], enter: impl FnOnce(&[u8])) -> Result<(), Why> {
    let mut buf = [0u8; HOOK_ARGS32_MAX];
    let n = narrow_hook_args(a64, &mut buf)?;
    enter(&buf[..n]);
    Ok(())
}

/// The guest's returned block -> the kernel's own 64-bit block, in place: Result, and the
/// struct win32k reads back for this hook. Everything else stays as the kernel wrote it.
pub fn widen_hook_reply(r32: &[u8], a64: &mut [u8]) -> Result<(), Why> {
    const SHORT: Why = b"reply shorter than its header\0";
    let result = rd_u32(r32, RESULT32).ok_or(SHORT)? as i32 as i64;
    a64.get_mut(RESULT64..RESULT64 + 8).ok_or(SHORT)?.copy_from_slice(&result.to_le_bytes());
    let hook = rd_u32(a64, 0).ok_or(SHORT)? as i32;
    let code = rd_u32(a64, 4).ok_or(SHORT)? as i32;
    let back: Option<&CbLayout> = match (hook, code) {
        (WH_CBT, HCBT_CREATEWND) => Some(&WOW64_CB_LAYOUT__HOOKPROC_CBT_CREATEWND_EXTRA_ARGUMENTS),
        (WH_CBT, HCBT_MOVESIZE) => Some(&RECTL),
        (WH_GETMESSAGE, _) => Some(&WOW64_CB_LAYOUT_tagMSG),
        _ => None,
    };
    if let Some(l) = back {
        let s = r32.get(HDR.size32..).ok_or(SHORT)?;
        let d = a64.get_mut(HDR.size64..).ok_or(SHORT)?;
        cb_up(l, s, d).ok_or(b"reply struct shorter than its layout\0" as Why)?;
    }
    Ok(())
}
