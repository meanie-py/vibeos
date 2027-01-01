"""
Positive/negative controls for the gate scanners — "an oracle needs an oracle".

WHY THIS EXISTS. A scanner that reports `0` is telling you one of two things and
does not know which: the tree is clean, or the matcher is dead. For the twelve
lints whose baseline is EMPTY those two outputs are byte-identical, so a broken
scanner is indistinguishable from a healthy one — and it fails silently, in the
direction that looks like success.

That is not hypothetical. Three real instances:

  * scan_bugcheck_codes reported a clean 0 for six weeks while
    `KeBugCheckEx(0x35u32, 0,0,0,0)` sat in classpnp-rust. Its regex required the
    digits to be followed directly by `,`/`)`, and the Rust type suffix broke the
    match. It survived the entire §9.113 sweep that existed to find exactly that
    (field manual §9.120).
  * verify_constants was blind to `CTL_CODE()` macros, so a garbage-translated
    IOCTL went unchecked — the class that cost the arm64 ramdisk 0x64/0x23 grind
    (tools/rustconv/tests/test_verify_constants_ctlcode.py).
  * marshalgen's report iterated the generator's own flagged set and so inherited
    its blind spot (§9.115); its audit read a stale build artifact (§9.115a).

WHAT A CONTROL PROVES, AND WHAT IT DOES NOT. The positive control proves the
matcher is ALIVE — it still fires on a shape we know is bad. The negative control
proves it is not merely trigger-happy (a scanner that flags everything also
"catches" every bug, and is equally useless). Neither proves COMPLETENESS: this
harness would have caught `0x35u32` only because a suffixed literal is in the
fixture below. So fixtures are seeded from REAL incidents in the field manual —
the one corpus guaranteed to contain shapes we actually got wrong — rather than
from what the regex obviously handles.

Adding a scanner? Add a Control here. If a scanner genuinely cannot be driven by
a fixture directory, add it to UNCOVERED with a reason: test_every_lint_is_
accounted_for fails on anything that is in neither list, so coverage gaps are
LOUD rather than silently absent. (A coverage table that quietly omits entries
would be the same bug this file exists to prevent.)
"""

from __future__ import annotations

import importlib.util
import os
import shutil
import subprocess
import sys
from contextlib import redirect_stderr, redirect_stdout
from dataclasses import dataclass, field
from io import StringIO
from pathlib import Path

import pytest
import vendored

REPO = Path(__file__).resolve().parent.parent


# Both historical spellings of the ks/pcix/ramdisk import bug. The first is what
# shipped for months (`ntoskrnl.dll`, a file that does not exist); the second is
# what the FIRST repair shipped, because rustc appends `.dll` even to a name that
# already has an extension (`ntoskrnl.exe.dll`).
# pcix PciBuildHackTable: ASSERT(!NT_SUCCESS(Status)) lowered with the condition as guard.
_ASSERT_POLARITY_BAD = """
unsafe fn f(Status: NTSTATUS) {
    if !NT_SUCCESS(Status) {
        RtlAssert(
            b"!NT_SUCCESS(Status)\\0".as_ptr() as PVOID,
            b"init.c\\0".as_ptr() as PVOID,
            670,
            null_mut(),
        );
    }
}
"""
_ASSERT_POLARITY_GOOD = _ASSERT_POLARITY_BAD.replace("if !NT_SUCCESS", "if NT_SUCCESS")

_RAWDYLIB_BAD = """\
#[link(name = "ntoskrnl", kind = "raw-dylib")]
extern "C" {
    fn IoAllocateIrp(n: i8, charge: i32) -> *mut u8;
}

#[link(name = "ntoskrnl.exe", kind = "raw-dylib")]
extern "C" {
    fn IoFreeIrp(irp: *mut u8);
}
"""

# The corrected form, plus the two bare names that are CORRECT and must not be
# flagged: ntdll really is ntdll.dll and hal really is hal.dll. A scanner that
# just demanded +verbatim everywhere would flag these and teach the next agent to
# write `ntdll.dll.dll`.
_RAWDYLIB_GOOD = """\
#[link(name = "ntoskrnl.exe", kind = "raw-dylib", modifiers = "+verbatim")]
extern "C" {
    fn IoAllocateIrp(n: i8, charge: i32) -> *mut u8;
}

#[link(name = "ntdll", kind = "raw-dylib")]
extern "C" {
    fn RtlInitUnicodeString(s: *mut u8, p: *const u16);
}

#[link(name = "hal", kind = "raw-dylib")]
extern "C" {
    fn KeStallExecutionProcessor(us: u32);
}

#[link(name = "ntoskrnl", kind = "static")]
extern "C" {
    fn NotRawDylibSoNotOurProblem();
}
"""


@dataclass
class Control:
    """One scanner + a fixture it MUST flag and one it must NOT."""

    name: str  # lint-spec name (must match source_lint_specs)
    script: str  # repo-relative path to the scanner
    argv: list[str] = field(default_factory=list)  # extra flags before the path
    bad: dict[str, str] = field(default_factory=dict)  # relpath -> known-BAD content
    good: dict[str, str] = field(default_factory=dict)  # relpath -> known-GOOD content
    # Some scanners take explicit FILES (scan_silent_failures reads each arg with
    # read_bytes and skips directories); others take a root to walk.
    pass_files: bool = False
    # Only files matching this suffix are handed over when pass_files is set —
    # a crate fixture ships a Cargo.toml the scanner must not be asked to parse.
    file_suffix: str = ".rs"
    # Fixtures with a complete, self-contained call graph can inject that
    # workspace through the scanner's API, without changing CLI/gate defaults.
    summary_workspace: bool = False
    # Local optional filtering only; the gate runs all controls.
    slow: bool = False


# ── fixtures, each seeded from a real incident ───────────────────────────────

# scan_undeclared_cfg. Seeded from cmd-rust 2026-12-05: cmd.rs's debug_mem cleanup gated its
# calls on `feature = "directory_stack"` / `"history"`, which the crate never declares, so both
# were always false and the cleanup silently never ran (windowscodecs wrote `#ifdef __REACTOS__`
# five ways the same week). GOOD: a declared feature, a build.rs cfg, and builtin target cfgs.
# scan_duplicate_conditions. Seeded from riched20 2026-12-05: EM_GETCHARFORMAT's four C size
# checks (CHARFORMATA/W, CHARFORMAT2A/W) came back as four CHARFORMAT2W, so every A or v1
# request returned 0 (1544 editor failures vs the C's 83); cryptnet's revocation check had
# the same collapse. GOOD: distinct operands, a mixed chain, a repeated side-effecting call
# (cmd's strtoclr.c), and string literals that differ only in content.
# scan_com_vtbl_c_abi. Seeded from urlmon 2026-12-06: c2rust drops __stdcall, so uri.c's
# IMarshalVtbl came back with `extern "C"` slots -- harmless on 64-bit, a stack imbalance on
# i386 at every call through the table. GOOD: the `"system"` form, a module-private table with
# no `*mut <Iface>` slot (cdecl in its C), and a waived cdecl table.
_COM_VTBL_BAD = """\
pub struct IMarshalVtbl {
    pub QueryInterface: Option<
        unsafe extern "C" fn(*mut IMarshal, *const IID, *mut *mut c_void) -> HRESULT,
    >,
    pub AddRef: Option<unsafe extern "C" fn(*mut IMarshal) -> ULONG>,
}
"""
_COM_VTBL_GOOD = """\
pub struct IMarshalVtbl {
    pub QueryInterface: Option<
        unsafe extern "system" fn(*mut IMarshal, *const IID, *mut *mut c_void) -> HRESULT,
    >,
    pub AddRef: Option<unsafe extern "system" fn(*mut IMarshal) -> ULONG>,
}
pub struct stgmed_objVtbl {
    pub release: unsafe extern "C" fn(*mut stgmed_obj_t),
}
pub struct IBarVtbl { // nolint: com-vtbl-c-abi (bar.h declares the slots __cdecl)
    pub f: Option<unsafe extern "C" fn(*mut IBar)>,
}
"""
_DUPCOND_BAD = """
fn f(dst: *mut X) -> i32 {
    if (*dst).cbSize as usize != core::mem::size_of::<CHARFORMAT2W>()
        && (*dst).cbSize as usize != core::mem::size_of::<CHARFORMAT2W>()
    {
        return 0;
    }
    1
}
"""
_DUPCOND_GOOD = """
fn f(dst: *mut X, s: &[u8]) -> i32 {
    if (*dst).cbSize as usize != core::mem::size_of::<CHARFORMATA>()
        && (*dst).cbSize as usize != core::mem::size_of::<CHARFORMAT2W>()
    {
        return 0;
    }
    if a == 1 && b || a == 1 && c {}
    if chop_blank(&mut s) != 0 || chop_blank(&mut s) != 0 {}
    if s == b"on" || s == b"off" {}
    1
}
"""
# scan_copy_arg_order. Seeded from riched20 2026-12-05: COPY_STYLE_ITEM_MEMCPY is
# `CopyMemory(fmt.member, mod->member, ..)`, dest first; the translation kept that order in
# copy_nonoverlapping (source first) and copied the old face back over the request. The C
# anchor is the REAL dll/win32/riched20/style.c. GOOD: the swapped (correct) call.
_COPY_ORDER_BAD = """
pub unsafe fn ME_ApplyStyle(fmt: CHARFORMAT2W, mod_0: *mut CHARFORMAT2W) {
    core::ptr::copy_nonoverlapping(
        &raw mut fmt.szFaceName as *mut WCHAR,
        &raw mut (*mod_0).szFaceName as *mut WCHAR,
        32,
    );
}
"""
_COPY_ORDER_GOOD = """
pub unsafe fn ME_ApplyStyle(fmt: CHARFORMAT2W, mod_0: *mut CHARFORMAT2W) {
    core::ptr::copy_nonoverlapping(
        &raw const (*mod_0).szFaceName as *const WCHAR,
        &raw mut fmt.szFaceName as *mut WCHAR,
        32,
    );
}
"""
# scan_place_over_nullable. Seeded from riched20 2026-12-05: row_from_cursor returned
# `addr_of_mut!((*item).member.row)` straight from ME_FindItemBack. On NULL that place is UB,
# LLVM deleted the finder's NULL exit, and every i386 test process read address 0 in
# WM_SETTEXT. GOOD: the guarded form, and an allocator (the C writes through it unchecked).
_PLACE_NULL_BAD = """
pub unsafe fn row_from_cursor(c: *mut C) -> *mut R {
    let mut item: *mut D = core::ptr::null_mut();
    item = ME_FindItemBack(run_get_di((*c).run), diStartRow);
    return core::ptr::addr_of_mut!((*item).member.row);
}
"""
_PLACE_NULL_GOOD = """
pub unsafe fn row_from_cursor(c: *mut C) -> *mut R {
    let mut item: *mut D = core::ptr::null_mut();
    item = ME_FindItemBack(run_get_di((*c).run), diStartRow);
    if item.is_null() {
        return core::ptr::null_mut();
    }
    return core::ptr::addr_of_mut!((*item).member.row);
}
pub unsafe fn make() -> *mut B {
    let p = FreeSelTool__new_0();
    return core::ptr::addr_of_mut!((*p).__base0);
}
"""
_UNDECLARED_CFG_MANIFEST = """[package]
name = "x-rust"
version = "0.1.0"

[features]
debug_mem = []
"""
_UNDECLARED_CFG_BAD = """
#[cfg(feature = "directory_stack")]
fn a() {}
fn b() { if cfg!(feature = "history") {} }
#[cfg(__REACTOS__)]
fn c() {}
"""
_UNDECLARED_CFG_GOOD = """
#[cfg(feature = "debug_mem")]
fn a() {}
#[cfg(all(target_arch = "x86", not(target_pointer_width = "64")))]
fn b() {}
#[cfg(any())]
fn c() {}
#[cfg(has_widl)]
fn d() {}
"""
_UNDECLARED_CFG_BUILD_RS = """fn main() {
    println!("cargo::rustc-check-cfg=cfg(has_widl)");
    println!("cargo:rustc-cfg=has_widl");
}
"""

# scan_hkey_zero_extend. Seeded from the ~14 preludes found 2026-10-10 (winlogon's preamble,
# iphlpapi's prelude): a predefined key cast through usize/u32 is 0x0000000080000002 on
# 64-bit where winreg.h's `(LONG)` makes it 0xFFFFFFFF80000002. GOOD: the sign-extending
# chain, and an unrelated 0x8000_0002 that is not a HKEY.
_HKEY_ZERO_EXTEND_BAD = """
pub const HKEY_LOCAL_MACHINE: HKEY = 0x8000_0002usize as HKEY;
const HKEY_USERS: HKEY = 0x80000003u32 as usize as HKEY;
unsafe fn f() { RegOpenKeyExW(0x80000001 as HKEY, k, 0, KEY_READ, &mut h); }
"""
_HKEY_ZERO_EXTEND_GOOD = """
pub const HKEY_LOCAL_MACHINE: HKEY = 0x8000_0002u32 as i32 as isize as HKEY;
const HKEY_USERS: HKEY = 0x80000003u32 as ::core::ffi::c_int as isize as HKEY;
const STATUS_GUARD_PAGE_VIOLATION: NTSTATUS = 0x8000_0001u32 as NTSTATUS;
"""

# scan_override_self_dispatch. Seeded from mspaint 2026-10-16: SmoothDrawTool::OnEndDraw's
# `ToolBase::OnEndDraw(bCancel)` dispatched back into itself. GOOD: the base's own body, and
# the same virtual called on ANOTHER object (a member), which is an ordinary virtual call.
_OVERRIDE_SELF_DISPATCH_BAD = """
impl SmoothDrawTool {
    pub unsafe fn OnEndDraw__body(&mut self, bCancel: BOOL) {
        let this_: *mut Self = self;
        (*this_).m_bDrawing = 0;
        (*this_).__base0.OnEndDraw(bCancel);
    }
}
"""
_OVERRIDE_SELF_DISPATCH_GOOD = """
impl SmoothDrawTool {
    pub unsafe fn OnEndDraw__body(&mut self, bCancel: BOOL) {
        let this_: *mut Self = self;
        (*this_).__base0.OnEndDraw__body(bCancel);
        (*(*this_).m_pChild).__base0.OnEndDraw(bCancel);
    }
}
"""

# mmc_new 2026-10-17: atl_rust's CAtlList::GetNext returns the element's SLOT; the cast read
# list-node memory as the window (WM_CLOSE to a bogus HWND, then a use-after-free).
_ATL_SLOT_CAST_BAD = """
unsafe fn close_all(this_: *mut CMainWnd) {
    let mut pos: POSITION = (*this_).m_ViewList.GetHeadPosition();
    while !pos.is_null() {
        let console: *mut CConsoleWnd = (*this_).m_ViewList.GetNext(&mut pos) as *mut CConsoleWnd;
        (*console).__base0.SendMessageW__0(WM_CLOSE, 0, 0);
    }
}
"""
_ATL_SLOT_CAST_GOOD = """
unsafe fn close_all(this_: *mut CMainWnd) {
    let mut pos: POSITION = (*this_).m_ViewList.GetHeadPosition();
    while !pos.is_null() {
        let console: *mut CConsoleWnd = *(*this_).m_ViewList.GetNext(&mut pos);
        (*console).__base0.SendMessageW__0(WM_CLOSE, 0, 0);
    }
}
"""

# scan_bugcheck_stubs. Seeded from fastfat 2026-07-26: three boots, three stubs
# (FatGenerateFileIdFromFcb -> FatOpenVolume -> ...), each a full build+boot to
# discover something the tree already knew. The GOOD case pins the two ways this
# scanner must NOT fire, both of which it got wrong on its first run:
#   * a faithful wrapper for a bugcheck MACRO is a real implementation, not a stub
#     (fastfat's FatBugCheck forwards A/B/C to KeBugCheckEx);
#   * the STUB_BUGCHECK #define itself contains the marker, and must not be
#     attributed to whatever function precedes it.
_STUBS_HEADER = """\
#define FooBugCheck(A,B,C) { KeBugCheckEx(0x23, __LINE__, A, B, C); }
#define FooSizeOf(X,OUT)   { *(OUT) = sizeof(*(X)); }
"""
_STUBS_BAD_C = """\
#define STUB_BUGCHECK() do { KeBugCheckEx(0x23, 0xDEAD0000, 0, 0, 0); } while(0)

/* A real wrapper for the FooBugCheck macro — forwards its args. NOT a stub. */
VOID FooBugCheck(ULONG_PTR A, ULONG_PTR B, ULONG_PTR C)
{
    KeBugCheckEx(0x23, 0x00010000 | (ULONG)(__LINE__), A, B, C);
}

/* Genuinely untranslated, and Rust declares it => reachable crash. */
NTSTATUS FooDismount(PVOID a) { (void)a; STUB_BUGCHECK(); return 0; }

/* A MACRO stubbed as a function: the extern decl can never resolve. */
ULONG FooSizeOf(PVOID a, PVOID b) { (void)a;(void)b; STUB_BUGCHECK(); return 0; }

/* Bugcheck stub that NO Rust module declares — unreachable, so not a finding. */
NTSTATUS FooNeverCalled(PVOID a) { (void)a; STUB_BUGCHECK(); return 0; }

/* Declared by Rust but never CALLED: the decl is what made this stub exist, and the
   real function is already translated as FooOrphanReal. ORPHAN_DECL, not a crash. */
NTSTATUS foo_orphan(PVOID a) { (void)a; STUB_BUGCHECK(); return 0; }
"""
_STUBS_BAD_RS = """\
extern "system" {
    fn FooDismount(a: *mut u8) -> i32;
    fn FooSizeOf(a: *mut u8, b: *mut u32);
    fn FooBugCheck(a: usize, b: usize, c: usize);
    fn foo_orphan(a: *mut u8) -> i32;
}

// FooDismount is genuinely reachable: something calls it. This is the case that
// separates a live crash from a dead declaration.
pub unsafe fn caller(a: *mut u8) -> i32 {
    // A commented-out call must NOT count as a call site — fastfat keeps the whole
    // original C body commented beside each translation:  foo_orphan(a);
    FooDismount(a)
}
"""
_STUBS_GOOD_C = """\
#define STUB_BUGCHECK() do { KeBugCheckEx(0x23, 0xDEAD0000, 0, 0, 0); } while(0)

/* Real wrapper — still must not be flagged. */
VOID FooBugCheck(ULONG_PTR A, ULONG_PTR B, ULONG_PTR C)
{
    KeBugCheckEx(0x23, 0x00010000 | (ULONG)(__LINE__), A, B, C);
}

/* Both former stubs are now real Rust; only unreachable ones remain here. */
NTSTATUS FooNeverCalled(PVOID a) { (void)a; STUB_BUGCHECK(); return 0; }
"""
_STUBS_GOOD_RS = """\
extern "system" {
    fn FooBugCheck(a: usize, b: usize, c: usize);
}
#[no_mangle]
pub unsafe extern "system" fn FooDismount(_a: *mut u8) -> i32 { 0 }
"""

# Two lanes both appending `### 9.122` at the tail on the same day. This exact
# shape has now happened six times; the merge that added this control WAS one.
_DOC_SECTIONS_BAD = """\
# Manual

### 9.121 (2026-07-25) Something earlier

Body.

### 9.122 (2026-07-25) Lane A appended here

Body.

### 9.122 (2026-07-24) Lane B independently picked the same number

Body.
"""

# The near-miss that broke this lint's FIRST regex: `9.6c`, `9.6c.1` and `9.6c.2`
# are three DISTINCT sections, and a pattern stopping at the letter suffix reports
# them as one triplicated number. The good fixture must contain the shape the
# scanner is most likely to over-match, or "no false positives" is untested.
_DOC_SECTIONS_GOOD = """\
# Manual

### 9.6c (2026-07-01) A lettered section

Body.

#### 9.6c.1 (2026-07-01) Its first sub-section

Body.

#### 9.6c.2 (2026-07-01) Its second sub-section

Body.

### 9.122 (2026-07-25) A uniquely numbered section

Body.
"""

_BUGCHECK_BAD = """\
#[no_mangle]
pub unsafe extern "system" fn Boom() {
    // The literal that hid from this very scanner for six weeks (§9.120).
    KeBugCheckEx(0x35u32, 0, 0, 0, 0);
}
"""
_BUGCHECK_GOOD = """\
#[no_mangle]
pub unsafe extern "system" fn Boom() {
    KeBugCheckEx(ntkrnl_sys::bugcodes::INVALID_AFFINITY_SET, 0, 0, 0, 0);
}
"""

# scan_ptr_byte_diff. The version.dll bug verbatim: C's `lpNextSlash - lpSubBlock` on LPCWSTR
# counts WCHARs, the translation subtracted addresses. The oracle is the REAL
# dll/win32/version/version.c (the scanner pairs by function name against tracked C), so
# the fixture keeps the real function name. GOOD holds the fix and the byte-offset shape
# that must stay silent: both operands byte pointers, which is address arithmetic.
_PTR_BYTE_DIFF_BAD = """\
unsafe fn VersionInfo32_QueryValue(info: *const u8, mut lpSubBlock: LPCWSTR) -> i32 {
    let mut lpNextSlash: LPCWSTR = lpSubBlock;
    let len = (lpNextSlash as isize - lpSubBlock as isize) as UINT;
    len as i32
}
"""
_PTR_BYTE_DIFF_GOOD = """\
unsafe fn VersionInfo32_QueryValue(info: *const u8, mut lpSubBlock: LPCWSTR) -> i32 {
    let mut lpNextSlash: LPCWSTR = lpSubBlock;
    let len = lpNextSlash.offset_from(lpSubBlock) as UINT;
    let base: *const u8 = info;
    let end: *const u8 = info;
    let bytes = (end as usize - base as usize) as UINT;
    (len + bytes) as i32
}
"""

# scan_misaligned_cast. cryptlib A_SHAFinal before the fix: the length words stored through
# `Buffer + Pad` cast to *mut u32 over a [u8; 72]. GOOD is the fix, plus a cast that is only
# PASSED on (never dereferenced here), which must stay silent.
_MISALIGNED_CAST_BAD = """\
pub unsafe fn A_SHAFinal(Pad: u32, LengthHi: u32) {
    let mut Buffer: [u8; 72] = [0; 72];
    let Count: *mut u32;
    Count = Buffer.as_mut_ptr().add(Pad as usize) as *mut u32;
    *Count.offset(0) = LengthHi;
}
"""
_MISALIGNED_CAST_GOOD = """\
pub unsafe fn A_SHAFinal(Pad: u32, LengthHi: u32) {
    let mut Buffer: [u8; 72] = [0; 72];
    let Count: *mut u32;
    Count = Buffer.as_mut_ptr().add(Pad as usize) as *mut u32;
    Count.offset(0).write_unaligned(LengthHi);
    consume(Buffer.as_mut_ptr() as *mut u32);
}
"""

# scan_constant_placement. A real C twin (drivers/usb/usbuhci/usbuhci.c) whose two
# isochronous limits came back in each other's places: the TD count holds the transfer
# size and vice versa. Every constant is present, so the fact seal's SET check passes;
# GOOD puts them back.
_PLACEMENT_BAD = """\
pub unsafe extern "system" fn UhciQueryEndpointRequirements(
    uhciExtension: PVOID,
    EndpointProperties: PUSBPORT_ENDPOINT_PROPERTIES,
    EndpointRequirements: PUSBPORT_ENDPOINT_REQUIREMENTS,
) {
    let TdCount: ULONG = (2 * UHCI_MAX_ISO_TRANSFER_SIZE) as ULONG;
    (*EndpointRequirements).MaxTransferSize = UHCI_MAX_ISO_TD_COUNT as ULONG;
}
"""
_PLACEMENT_GOOD = (
    _PLACEMENT_BAD.replace("UHCI_MAX_ISO_TRANSFER_SIZE) as", "@@) as")
    .replace("= UHCI_MAX_ISO_TD_COUNT as", "= UHCI_MAX_ISO_TRANSFER_SIZE as")
    .replace("@@", "UHCI_MAX_ISO_TD_COUNT")
)

# scan_dropped_null_guard. compress before the fix: compress.c forwards final_size to
# lznt1_decompress, whose `if (final_size)` is the guard — so this also pins the one-level
# call-through. The fixture path shares `compress` with sdk/lib/rtl/compress.c, which is
# what makes that the twin; GOOD is the guarded store.
_NULL_GUARD_BAD = """\
pub unsafe extern "system" fn RtlDecompressFragment(
    format: u16, uncompressed: *mut u8, uncompressed_size: u32, compressed: *const u8,
    compressed_size: u32, offset: u32, final_size: *mut u32, workspace: *mut u8,
) -> i32 {
    *final_size = 0;
    0
}
"""
_NULL_GUARD_GOOD = """\
pub unsafe extern "system" fn RtlDecompressFragment(
    format: u16, uncompressed: *mut u8, uncompressed_size: u32, compressed: *const u8,
    compressed_size: u32, offset: u32, final_size: *mut u32, workspace: *mut u8,
) -> i32 {
    if !final_size.is_null() {
        *final_size = 0;
    }
    0
}
"""

# scan_store_on_failure. compress before the fix: lznt1_decompress writes *final_size only
# at its `out:` label, after every `return STATUS_BAD_COMPRESSION_BUFFER`; the Rust wrote it
# and then returned whatever status came back. The pairing needs a `rust/<crate>/` path.
_STORE_ON_FAILURE_BAD = """\
pub unsafe extern "system" fn RtlDecompressFragment(
    format: u16, uncompressed: *mut u8, uncompressed_size: u32, compressed: *const u8,
    compressed_size: u32, offset: u32, final_size: *mut u32, workspace: *mut u8,
) -> u32 {
    let result = decompress(uncompressed, compressed, offset);
    if !final_size.is_null() {
        *final_size = result.bytes_written as u32;
    }
    result.status
}
"""
# The GOOD fixture also carries the idioms that must stay quiet: a store dominated by a
# success test, and COM's `*pp = NULL` before a failure return.
_STORE_ON_FAILURE_GOOD = """\
pub unsafe extern "system" fn RtlDecompressFragment(
    format: u16, uncompressed: *mut u8, uncompressed_size: u32, compressed: *const u8,
    compressed_size: u32, offset: u32, final_size: *mut u32, workspace: *mut u8,
) -> u32 {
    let result = decompress(uncompressed, compressed, offset);
    if result.status == STATUS_SUCCESS && !final_size.is_null() {
        *final_size = result.bytes_written as u32;
    }
    result.status
}
pub unsafe extern "system" fn RtlCompressBuffer(
    format: u16, src: *const u8, src_size: u32, dst: *mut u8, dst_size: u32,
    chunk: u32, final_size: *mut u32, workspace: *mut u8,
) -> u32 {
    if format == 0 {
        return STATUS_INVALID_PARAMETER;
    }
    match compress(dst, src) {
        Ok(n) => {
            *final_size = n as u32;
            STATUS_SUCCESS
        }
        Err(st) => st,
    }
}
"""

# scan_bool_width, narrow-definition half. userenv before the fix: RefreshPolicy exported
# `-> u8` where gpolicy.c returns BOOL, so every C caller tested all of EAX against a
# callee that set AL. The DECL half: a Rust extern declaring the u8 definition `-> BOOL`.
_BOOL_WIDTH_BAD = {
    "rust/userenv-rust/src/gpolicy.rs": """\
#[no_mangle]
pub unsafe extern "system" fn RefreshPolicy(bMachine: BOOL) -> u8 {
    1u8
}
#[no_mangle]
pub unsafe extern "system" fn MyNarrowHelper() -> u8 {
    1u8
}
""",
    "rust/caller-rust/src/lib.rs": """\
extern "system" {
    fn MyNarrowHelper() -> i32;
}
""",
    # Per-arch cfg twins of one export, only one of them widened.
    "rust/win32k-rust/src/region.rs": """\
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "fastcall" fn MyRegionTest(p: PREGION) -> BOOL { 1 }
#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn MyRegionTest(p: PREGION) -> u8 { 1 }
""",
}
_BOOL_WIDTH_GOOD = {
    "rust/userenv-rust/src/gpolicy.rs": """\
#[no_mangle]
pub unsafe extern "system" fn RefreshPolicy(bMachine: BOOL) -> BOOL {
    1
}
#[no_mangle]
pub unsafe extern "system" fn MyNarrowHelper() -> u8 {
    1u8
}
""",
    "rust/caller-rust/src/lib.rs": """\
extern "system" {
    fn MyNarrowHelper() -> u8;
}
""",
    "rust/win32k-rust/src/region.rs": """\
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "fastcall" fn MyRegionTest(p: PREGION) -> BOOL { 1 }
#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "C" fn MyRegionTest(p: PREGION) -> BOOL { 1 }
""",
}

# scan_cfg_vs_c. user32 before the fix: class.c's `#ifdef _WIN64` index check was
# translated as amd64-only, so arm64 returned a truncated pointer for GCLP_* indices.
_WIN64_CFG_BAD = """\
pub unsafe extern "system" fn GetClassLongW(hWnd: HWND, nIndex: i32) -> u32 {
    let mut Ret: usize = 0;
    #[cfg(target_arch = "x86_64")]
    {
        Ret = 1;
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        Ret = 2;
    }
    Ret as u32
}
"""
_WIN64_CFG_GOOD = _WIN64_CFG_BAD.replace('target_arch = "x86_64"', 'target_pointer_width = "64"')

# Its UP/SMP axis. bug.c freezes the other CPUs under `#ifdef CONFIG_SMP`; the Rust gated
# that on an ARCH, so it froze in UP builds and never on arm64 SMP. `feature = "smp"` is
# how Rust spells CONFIG_SMP (ntkrnlmp).
_SMP_CFG_BAD = """\
pub unsafe extern "system" fn KeBugCheckWithTf(BugCheckCode: u32, TrapFrame: PVOID) {
    #[cfg(target_arch = "x86")]
    {
        KxFreezeExecution();
    }
    KiDisplayBlueScreen(BugCheckCode);
}
"""
_SMP_CFG_GOOD = _SMP_CFG_BAD.replace('target_arch = "x86"', 'feature = "smp"')

# The same scanner's no-C half: an orphaned cfg (its fastcall twin deleted) stacked onto
# the next item ANDs to "never", compiling RtlPrefetchMemoryNonTemporal out on every arch.
_DEAD_CFG_BAD = """\
#[cfg(not(target_arch = "x86"))]
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "fastcall" fn RtlPrefetchMemoryNonTemporal(_Source: PVOID, _Length: SIZE_T) {}
"""
_DEAD_CFG_GOOD = """\
#[cfg(target_arch = "x86")]
#[no_mangle]
pub unsafe extern "fastcall" fn RtlPrefetchMemoryNonTemporal(_Source: PVOID, _Length: SIZE_T) {}
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub fn allowed() {}
"""

# scan_fnclass_cc. cdrom.h declares `EVT_WDF_WORKITEM DeviceRestoreDefaultSpeed;`, a WDF
# work item the framework calls stdcall on i386; the Rust defined it cdecl (2026-10-17).
_FNCLASS_BAD = """\
#[no_mangle]
pub unsafe extern "C" fn DeviceRestoreDefaultSpeed(WorkItem: WDFWORKITEM) {}
"""
_FNCLASS_GOOD = """\
#[no_mangle]
pub unsafe extern "system" fn DeviceRestoreDefaultSpeed(WorkItem: WDFWORKITEM) {}
#[no_mangle]
pub unsafe extern "C" fn StringsAreMatched(a: *const i8, b: *const i8) -> u8 { 0 }
"""

# scan_version_vs_c. fastfat lockctrl.c gates the "only when it interferes with oplocks"
# filter on NTDDI_WIN8; the WS03 build checks the oplock for every lock request and never
# asks FsRtlAreThereWaitingFileLocks. The Rust asked it eagerly, ahead of the cfg! test.
_VERSION_BAD = """\
pub unsafe extern "C" fn FatCommonLockControl(IrpContext: PIRP_CONTEXT, Irp: PIRP) -> NTSTATUS {
    let has_waiting_locks = !is_lock && FsRtlAreThereWaitingFileLocks(lock) != 0;
    if !cfg!(ntddi_ge_ntddi_win8) || is_lock_within_size || has_waiting_locks {
        FsRtlCheckOplock(oplock, Irp);
    }
    0
}
"""
_VERSION_GOOD = """\
pub unsafe extern "C" fn FatCommonLockControl(IrpContext: PIRP_CONTEXT, Irp: PIRP) -> NTSTATUS {
    if !cfg!(ntddi_ge_ntddi_win8)
        || is_lock_within_size
        || (!is_lock && FsRtlAreThereWaitingFileLocks(lock) != 0)
    {
        FsRtlCheckOplock(oplock, Irp);
    }
    0
}
"""

# null_offset_to_offset_of --lint. Seeded from eventlog file.rs and Wine's LIST_ENTRY: a
# field projection through null is UB even under &raw / addr_of!, offset_of! is the same
# number defined.
_NULL_PLACE_BAD = """\
unsafe fn f(e: PLIST_ENTRY) -> PLOGFILE {
    let off = &raw mut (*::core::ptr::null_mut::<LOGFILE>()).ListEntry as ULONG_PTR;
    (e as ULONG_PTR).wrapping_sub(off) as PLOGFILE
}
"""
_NULL_PLACE_GOOD = """\
unsafe fn f(e: PLIST_ENTRY) -> PLOGFILE {
    // was &raw mut (*core::ptr::null_mut::<LOGFILE>()).ListEntry
    let off = core::mem::offset_of!(LOGFILE, ListEntry) as ULONG_PTR;
    (e as ULONG_PTR).wrapping_sub(off) as PLOGFILE
}
"""

_BITWISE_NOT_BAD = """\
pub unsafe fn adjust_fua(flags: u32, special: u32) -> bool {
    // C: DEV_WRITE_CACHE && !DEV_POWER_PROTECTED && !CLASS_SPECIAL_FUA_NOT_SUPPORTED.
    // Both negated guards are BITWISE not -> constant true -> both guards dead.
    (flags & 0x1) != 0 && !(flags & 0x10) != 0 && !(special & 0x80) != 0
}
pub unsafe fn prepare_copy(Success: u8) -> u32 {
    // C: if (!Success) -- usetup quit every install. The `if` before the `!` once read as
    // a macro name, so the bare `!x != 0` form was invisible.
    if !Success != 0 {
        return 29;
    }
    24
}
"""

# The GOOD fixture carries the fix AND both idioms the scanner must never flag. Without
# them a scanner that simply matched every `!` would still pass its negative control.
_BITWISE_NOT_GOOD = """\
pub unsafe fn adjust_fua(flags: u32, special: u32) -> bool {
    (flags & 0x1) != 0 && (flags & 0x10) == 0 && (special & 0x80) == 0
}
pub fn unknown_flag_test(opts: u32) -> bool {
    // `x & !MASK` — genuinely bitwise, genuinely wanted: "any bit outside MASK?"
    (opts & !(0x1u32 | 0x2u32)) != 0
}
pub fn layout_check() {
    // A MACRO bang, not the not-operator.
    assert!(core::mem::offset_of!(SomeStruct, first_field) == 0);
}
pub fn deliberate(x: u32) -> bool {
    !x != 0 // nolint: bitwise-not-bool (complement really is wanted)
}
"""

# scan_abandoned_translation. Seeded from kernel32 NLS_EnumCalendarInfo (2026-11-08): the model
# narrated giving up inside the function and left an exitless loop, so EnumCalendarInfo hung.
_ABANDONED_BAD = """\
unsafe fn enum_calendars() -> i32 {
    loop {
        match state {
            3 => {
                // This is getting too complex. Let me just use the anchor's code.
            }
            _ => {}
        }
    }
}
"""

_ABANDONED_GOOD = """\
unsafe fn enum_calendars() -> i32 {
    // The C gives up after three retries, and so do we.
    // Let the caller decide; actually returning 0 here matches Windows.
    0
}
"""

# scan_flag_word_raw_hex. Seeded from win32k DC_vPrepareDCsForBlit (2026-11-08): the C tests
# DIRTY_TEXT (0x4); the translation recalled 0x8 (DIRTY_BACKGROUND), so a DC with a dirty
# background re-realized its text brush on every blit and SetPixel painted black.
_FLAG_WORD_HEX_BAD = """\
pub unsafe fn prepare(pdc: PDC) {
    if (*(*pdc).pdcattr).ulDirty_ & (0x00000020 | 0x00000002) != 0 {
        DC_vUpdateFillBrush(pdc);
    }
    if (*(*pdc).pdcattr).ulDirty_ & 0x00000008 != 0 {
        DC_vUpdateTextBrush(pdc);
    }
}
"""

# The GOOD fixture keeps a hex literal NEAR the flag word (a comparison after the mask,
# and an unrelated `flags` field), so a scanner flagging any hex on the line fails it.
_FLAG_WORD_HEX_GOOD = """\
pub unsafe fn prepare(pdc: PDC, w: PWND, obj: *mut OBJ) {
    if (*(*pdc).pdcattr).ulDirty_ & (DIRTY_FILL | DC_BRUSH_DIRTY) != 0 {
        DC_vUpdateFillBrush(pdc);
    }
    if (*w).style & WS_CHILD != 0 && (*w).cx == 0x10 {
        (*w).state2 &= !WNDS2_SMALLICONFROMWMQUERYDRAG;
    }
    let low = (*obj).flags & 0xff;
}
"""

_ASSERT_UB_BAD = """\
pub unsafe fn paged_thing() {
    // PAGED_CODE() — a DBG-only diagnostic, lowered to UB (§9.120).
    if KeGetCurrentIrql() > APC_LEVEL {
        core::hint::unreachable_unchecked();
    }
}
pub unsafe fn asserted_thing(p: *const u8) {
    // The second lowering of the same class: a panic!, which in kernel mode is a
    // SILENT HANG (the panic handler loops forever). Worse than the bugcheck variant.
    if p.is_null() {
        panic!("NT_ASSERT failed");
    }
}
"""
_ASSERT_UB_GOOD = """\
pub unsafe fn paged_thing() {
    if KeGetCurrentIrql() > APC_LEVEL {
        DbgPrint(b"NTDDK: Pageable code called at IRQL > APC_LEVEL\\n\\0".as_ptr() as *const i8);
    }
}
pub unsafe fn asserted_thing(p: *const u8) {
    // The faithful lowering: what C's ASSERT calls under DBG. Prints and RETURNS.
    if p.is_null() {
        RtlAssert(
            b"p != NULL\\0".as_ptr() as *mut core::ffi::c_void,
            b"good.rs\\0".as_ptr() as *mut core::ffi::c_void,
            line!(),
            core::ptr::null_mut::<i8>(),
        );
    }
}
pub unsafe fn reports_unimplemented() {
    // ReactOS's UNIMPLEMENTED macro: the macro name is TEXT inside a format string.
    // This neither panics nor hangs, and flagging it is the false positive that made
    // the scanner report pcix/fdo.rs twice. Literals must be blanked before matching.
    DbgPrint(b"WARNING:  %s at %s:%d is unimplemented!()\\n\\0".as_ptr() as *const i8);
}
#[cfg(target_arch = "aarch64")]
pub unsafe fn port_io() -> u8 {
    // A hang macro with no assert origin is legitimate — this branch genuinely cannot
    // run. Only an assert-DERIVED one is a defect, so the origin test is what gates.
    unreachable!("x86 port I/O is not used on the arm64 UEFI loader")
}
"""

_MAGIC_OFFSET_BAD = """\
pub unsafe fn read_field(p: *const u8) -> u64 {
    // Suffixed literal — the shape that evaded this scanner's \\b anchor.
    *(p.byte_add(0x18usize) as *const u64)
}
"""
_MAGIC_OFFSET_GOOD = """\
pub unsafe fn read_field(p: *const Thing) -> u64 {
    *((p as *const u8).byte_add(core::mem::offset_of!(Thing, field)) as *const u64)
}
"""

_LINT_KERNEL_BAD = """\
#[no_mangle]
pub unsafe extern "system" fn GetThing(OutValue: *mut u32) {
    // Unprotected output write — the captures(none) -> ud2 class.
    *OutValue = 42;
}
"""
_LINT_KERNEL_GOOD = """\
#[no_mangle]
pub unsafe extern "system" fn GetThing(OutValue: *mut u32) {
    core::ptr::write_volatile(OutValue, 42);
}
"""

_SILENT_FAIL_BAD = """\
pub unsafe fn spin() {
    let v: Result<u32, u32> = Err(1);
    let _x = v.unwrap();
    loop {}
}
"""
_SILENT_FAIL_GOOD = """\
pub unsafe fn spin() -> Result<u32, u32> {
    let v: Result<u32, u32> = Err(1);
    v
}
"""

_DANGLING_BAD = """\
pub unsafe fn name_ptr() -> *const u16 {
    // C's `WCHAR foo[] = L"x"` has real storage; the transmute temporary does not.
    let p = core::mem::transmute::<[u8; 4], [u16; 2]>(*b"a\\0b\\0").as_ptr();
    p
}
"""
_DANGLING_GOOD = """\
pub unsafe fn name_ptr() -> *const u16 {
    static NAME: [u16; 2] = [0x61, 0x00];
    NAME.as_ptr()
}
"""

# scan_opaque_ptr_arith. Seeded from consrv's handle table (2026-09-23): the
# field is typed by bindgen as a pointer to an opaque 1-byte stub, so .add(i)
# strides one byte. The fixture ships its own bindgen stand-in, because the
# scanner reads field types from *-sys bindgen files.
_OPAQUE_BINDGEN = """\
pub struct _IO_HANDLE {
    pub _address: u8,
}
pub struct _PROCESS_DATA {
    pub HandleTable: *mut _IO_HANDLE,
}
"""
_OPAQUE_BAD = """\
pub unsafe fn get(pd: *mut _PROCESS_DATA, i: usize) -> *mut RealHandle {
    (*pd).HandleTable.add(i) as *mut RealHandle
}
"""
_OPAQUE_GOOD = """\
pub unsafe fn get(pd: *mut _PROCESS_DATA, i: usize) -> *mut RealHandle {
    ((*pd).HandleTable as *mut RealHandle).add(i)
}
"""

# scan_cdecl_alias. Seeded from fastfat's rust_cohab_forceinline.c (2026-09-26): the
# bare cdecl name aliased onto the stdcall body double-pops the arguments. The GOOD side
# keeps an @0 alias (sound: both conventions are the same code) and a real thunk.
_CDECL_ALIAS_BAD = r"""
__asm__(".globl _KeInitializeSpinLock\n"
        ".set _KeInitializeSpinLock, _KeInitializeSpinLock@4\n");
"""
_CDECL_ALIAS_GOOD = r"""
__asm__(".globl _KeGetCurrentProcessorNumber\n"
        ".set _KeGetCurrentProcessorNumber, _KeGetCurrentProcessorNumber@0");
__asm__(".globl _KeInitializeSpinLock\n_KeInitializeSpinLock:\n"
        " pushl 4(%esp)\n call _KeInitializeSpinLock@4\n ret\n");
"""


# scan_fnptr_abi_transmute. Seeded from consrv's GuiVtbl (2026-09-23): a plain
# Rust fn put in an NTAPI slot through `as *const ()`, which is fine on 64-bit
# and a csrss crash on i386. GOOD is the fixed shape: extern "system", passed
# directly, plus a foreign decl (body-less, inside an extern block) that must
# not be mistaken for a Rust-ABI fn.
_FNABI_BAD = """\
pub unsafe fn InitFrontEnd(this: *mut u8) -> i32 { 0 }
pub static SLOT: Option<unsafe extern "system" fn(*mut u8) -> i32> =
    unsafe { Some(core::mem::transmute(InitFrontEnd as *const ())) };
"""
# Second shape (classpnp 2026-09-26): the source type SAYS extern "C", so rustc
# agrees with the fn, and the inferred target re-types it for an NTAPI slot.
_FNABI_BAD_TYPED = """\
pub unsafe extern "C" fn Done(d: *mut u8, i: *mut u8, c: *mut u8) -> i32 { 0 }
pub unsafe fn f(irp: *mut u8) {
    IoSetCompletionRoutine(
        irp,
        Some(core::mem::transmute::<unsafe extern "C" fn(*mut u8, *mut u8, P) -> i32, _>(Done)),
        core::ptr::null_mut(), 1, 1, 1,
    );
}
"""
# scan_entry_point_cc. Seeded from wshtcpip (2026-10-17): an `extern "C"` DllMain defines
# `_DllMain` on i386 where crt-startup calls `_DllMain@12`, so the module's own never runs.
_ENTRYCC_BAD = """\
#[no_mangle]
pub unsafe extern "C" fn DllMain(hInstDll: HANDLE, dwReason: ULONG, Reserved: PVOID) -> BOOL {
    1
}
"""
_ENTRYCC_GOOD = """\
#[no_mangle]
pub unsafe extern "system" fn DllMain(hInstDll: HANDLE, dwReason: ULONG, Reserved: PVOID) -> BOOL {
    1
}
#[no_mangle]
pub unsafe extern "C" fn CreateShellLink() -> i32 {
    0
}
// hal's pnpdd: an unmangled DriverEntry handed to IoCreateDriver by pointer is fine.
unsafe extern "system" fn DriverEntry(driver: PDRIVER_OBJECT, _r: PUNICODE_STRING) -> NTSTATUS {
    0
}
unsafe fn start() {
    IoCreateDriver(&mut name, DriverEntry);
}
"""
# scan_container_ptr_read. Seeded from fontext (2026-10-18): the font cache was a bitwise
# copy of a list the list then freed.
_CPR_BAD = "fn f() { m.Add(core::ptr::read(l.GetNext(&mut it))); }\n"
_CPR_GOOD = "fn f() { while let Some(e) = l.RemoveHead() { m.Add(e); } }\n"
# scan_minmax_narrowing. Seeded from cc's CcZeroData (2026-11-01): a LONGLONG length cut to
# ULONG before the min, so a 4 GiB range became a 0-byte chunk and the loop never ended.
_MMN_BAD = (
    "pub struct LARGE_INTEGER { pub QuadPart: LONGLONG }\n"
    "fn z(e: *const LARGE_INTEGER, s: *const LARGE_INTEGER) {\n"
    "    let length = (*e).QuadPart - (*s).QuadPart;\n"
    "    let c = core::cmp::min(length as ULONG, MAX_ZERO_LENGTH);\n}\n"
)
_MMN_GOOD = _MMN_BAD.replace(
    "min(length as ULONG, MAX_ZERO_LENGTH)", "min(length, MAX_ZERO_LENGTH as LONGLONG) as ULONG"
)
# scan_guid_values. Seeded from stobject (2026-10-18): CGID_ShellServiceObject written from
# memory, Data1 one digit off, so explorer's Exec never started the tray.
_GUID_SDK = "DEFINE_OLEGUID(CGID_ShellServiceObject, 0x000214D2, 0, 0);\n"
_GUID_RS = (
    "const CGID_ShellServiceObject: GUID = GUID {{ Data1: {d1}, Data2: 0x0000, Data3: 0x0000, "
    "Data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46] }};\n"
)
# scan_proc_esrch. Seeded from test_buildbench._fixture_alive (2026-11-22): a process
# reaped between the /proc/<pid>/stat open and read raises ProcessLookupError, which an
# `except FileNotFoundError` alone lets escape.
_PROCESRCH_BAD = """\
from pathlib import Path


def alive(pid):
    try:
        return Path(f"/proc/{pid}/stat").read_text().split()[2] not in ("Z", "X")
    except FileNotFoundError:
        return False
"""
_PROCESRCH_GOOD = _PROCESRCH_BAD.replace(
    "except FileNotFoundError:", "except (FileNotFoundError, ProcessLookupError):"
)
# scan_dead_seh_handlers. Seeded from PsSuspendThread (2026-11-06): the C guards
# KeSuspendThread, which RAISES STATUS_SUSPEND_COUNT_EXCEEDED, with an __except; the Rust kept
# the call and dropped the handler, so a 128th SuspendThread from user mode bugchecked.
_DEADSEH_C = """\
NTSTATUS NTAPI PsSuspendThread(IN PETHREAD Thread, OUT PULONG PreviousCount OPTIONAL)
{
    NTSTATUS Status = STATUS_SUCCESS;
    ULONG OldCount = 0;
    _SEH2_TRY
    {
        OldCount = KeSuspendThread(&Thread->Tcb);
    }
    _SEH2_EXCEPT(_SEH2_GetExceptionCode() == STATUS_SUSPEND_COUNT_EXCEEDED)
    {
        Status = _SEH2_GetExceptionCode();
    }
    _SEH2_END;
    if (PreviousCount) *PreviousCount = OldCount;
    return Status;
}
"""
_DEADSEH_BAD = """\
#[no_mangle]
pub unsafe extern "system" fn PsSuspendThread(
    thread: PETHREAD,
    previous_count: *mut ULONG,
) -> NTSTATUS {
    let old_count = KeSuspendThread(core::ptr::addr_of_mut!((*thread).Tcb) as PKTHREAD);
    if !previous_count.is_null() { *previous_count = old_count; }
    STATUS_SUCCESS
}
"""
_DEADSEH_GOOD = """\
#[no_mangle]
pub unsafe extern "system" fn PsSuspendThread(
    thread: PETHREAD,
    previous_count: *mut ULONG,
) -> NTSTATUS {
    let mut old_count = 0u32;
    let status = ntkrnl_sys::seh::try_except(
        &mut old_count,
        |c| *c = KeSuspendThread(core::ptr::addr_of_mut!((*thread).Tcb) as PKTHREAD),
        |code| code == STATUS_SUSPEND_COUNT_EXCEEDED,
    );
    if !previous_count.is_null() { *previous_count = old_count; }
    status
}
"""
# scan_mingw_c_vtable. Seeded from ntobjshex's probe (2026-11-01): mingw's C-mode
# IExtractIconW has no IUnknown slots, so lpVtbl->GetIconLocation called QueryInterface.
_MINGWVT_HEAD = "#define COBJMACROS\n#include <windows.h>\n#include <shlobj.h>\n"
_MINGWVT_BAD = (
    _MINGWVT_HEAD
    + """\
void f(IExtractIconW *ei, WCHAR *file, int *index, UINT *flags)
{
    ei->lpVtbl->GetIconLocation(ei, GIL_FORSHELL, file, MAX_PATH, index, flags);
}
"""
)
_MINGWVT_GOOD = (
    _MINGWVT_HEAD
    + """\
typedef struct
{
    void *QueryInterface, *AddRef, *Release;
    HRESULT(STDMETHODCALLTYPE *GetIconLocation)(IExtractIconW *, UINT, LPWSTR, UINT, int *, UINT *);
} Slots;
void f(IExtractIconW *ei, IShellFolder *sf, WCHAR *file, int *index, UINT *flags)
{
    (*(Slots **)ei)->GetIconLocation(ei, GIL_FORSHELL, file, MAX_PATH, index, flags);
    sf->lpVtbl->Release(sf);
}
"""
)
# scan_uncalled_ctor_hook. Seeded from acppage (2026-10-17): a hand-banked constructor without
# cpp_app's `m_psp = T::__psp_init(this_)` prologue line left the PROPSHEETPAGE zeroed.
_CTORHOOK_HOOK = """\
impl CPage {
    pub unsafe fn __psp_init(this_: *mut CPage) -> PropSheetPage {
        property_page_init(this_, 100, core::ptr::null())
    }
}
"""
_CTORHOOK_BAD = (
    _CTORHOOK_HOOK
    + """\
impl CPage {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).m_psp.dwFlags |= PSP_USETITLE;
    }
}
"""
)
_CTORHOOK_GOOD = (
    _CTORHOOK_HOOK
    + """\
impl CPage {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).m_psp = CPage::__psp_init(this_);
        (*this_).m_psp.dwFlags |= PSP_USETITLE;
    }
}
"""
)

# scan_local_overlength. Seeded from kernel32's GetFileInformationByHandle (2026-10-18).
_OVERLEN_BAD = """\
pub unsafe fn f(h: HANDLE) {
    let mut Io: IO_STATUS_BLOCK = core::mem::zeroed();
    let mut Vol: FILE_FS_VOLUME_INFORMATION = core::mem::zeroed();
    let mut Name: [WCHAR; 255] = [0; 255];
    NtQueryVolumeInformationFile(h, &mut Io, &mut Vol as *mut _ as PVOID,
        (core::mem::size_of::<FILE_FS_VOLUME_INFORMATION>()
            + core::mem::size_of::<[WCHAR; 255]>()) as ULONG, 1);
}
"""
_OVERLEN_GOOD = """\
#[repr(C)]
struct VolumeInfo { Vol: FILE_FS_VOLUME_INFORMATION, Name: [WCHAR; 255] }
pub unsafe fn f(h: HANDLE) {
    let mut Io: IO_STATUS_BLOCK = core::mem::zeroed();
    let mut Vol: VolumeInfo = core::mem::zeroed();
    NtQueryVolumeInformationFile(h, &mut Io, &mut Vol as *mut _ as PVOID,
        core::mem::size_of::<VolumeInfo>() as ULONG, 1);
}
"""

_FNABI_GOOD = """\
pub unsafe extern "system" fn InitFrontEnd(this: *mut u8) -> i32 { 0 }
pub static SLOT: Option<unsafe extern "system" fn(*mut u8) -> i32> = Some(InitFrontEnd);
extern "system" {
    fn Foreign(x: *mut u8) -> i32;
}
pub static SLOT2: Option<unsafe extern "system" fn(*mut u8) -> i32> =
    unsafe { Some(core::mem::transmute(Foreign as *const ())) };
pub unsafe extern "C" fn cexit(code: i32) -> ! { loop {} }
pub static EXIT: unsafe extern "C" fn(i32) =
    unsafe { core::mem::transmute::<unsafe extern "C" fn(i32) -> !, _>(cexit) };
"""

# scan_unaligned_wide. Seeded from ws2_32's L"LibraryPath" (2026-10-04): a UTF-16 literal
# spelled as a byte string and cast to a wide pointer, alignment 1, which landed on an odd
# address and failed the kernel's ProbeForRead. GOOD has the aligned macro form and a narrow
# C string that must not be mistaken for a wide one.
_UNALIGNED_WIDE_BAD = """\
pub unsafe fn f() {
    RegQueryValueExW(key, b"L\\0i\\0b\\0\\0\\0".as_ptr() as LPCWSTR, 0 as _);
}
"""
_UNALIGNED_WIDE_GOOD = """\
pub unsafe fn f() {
    RegQueryValueExW(key, win32macros_rust::wide_bytes!(b"L\\0i\\0b\\0\\0\\0") as LPCWSTR, 0 as _);
    OutputDebugStringA(b"text\\0".as_ptr() as PCSTR);
}
"""

# scan_wide_byte_copy. Seeded from fastfat's FatQueryDirectory (2026-09-23): the
# C's RtlCopyMemory byte count kept as the element count of a u16 copy. GOOD has
# the fixed byte copy, a count already in WCHARs (/ size_of), and an ANSI copy
# whose uncast .Buffer must not be mistaken for a wide one.
_WIDEBYTE_BAD = """\
pub unsafe fn f(name: *const UNICODE_STRING, dst: *mut u8, BytesConverted: u32) {
    core::ptr::copy_nonoverlapping(
        (*name).Buffer,
        dst as *mut u16,
        BytesConverted as usize,
    );
}
"""
_WIDEBYTE_GOOD = """\
pub unsafe fn f(name: *const UNICODE_STRING, dst: *mut u8, BytesConverted: u32) {
    core::ptr::copy_nonoverlapping((*name).Buffer as *const u8, dst, BytesConverted as usize);
    core::ptr::copy_nonoverlapping(
        (*name).Buffer,
        dst as *mut u16,
        (*name).Length as usize / core::mem::size_of::<u16>(),
    );
}
pub unsafe fn g(a: *const ANSI_STRING, out: *mut i8) {
    core::ptr::copy_nonoverlapping((*a).Buffer, out, (*a).Length as usize);
}
"""

# scan_typed_byte_copy. Seeded from partmgr's FdoIoctlDiskGetDriveLayoutEx (2026-10-07):
# `as *const _` inferred the struct from the source, so the byte count became a struct
# count. GOOD: the fixed byte copy, a double cast that ends in u8, an element count, and an
# uncast struct copy whose `...Size` names an entry count.
_TYPEDBYTE_BAD = """\
pub unsafe fn f(Irp: PIRP, size: usize) {
    let mut layoutEx: *mut _DRIVE_LAYOUT_INFORMATION_EX = core::ptr::null_mut();
    core::ptr::copy_nonoverlapping(
        layoutEx as *const _,
        (*Irp).AssociatedIrp.SystemBuffer as *mut _,
        size,
    );
}
pub unsafe fn g(a: *const ENTRY, b: *mut ENTRY, n: usize) {
    core::ptr::copy_nonoverlapping(a, b, n * core::mem::size_of::<ENTRY>());
}
"""
_TYPEDBYTE_GOOD = """\
pub unsafe fn f(Irp: PIRP, size: usize, h: *const HDR, out: *mut u8) {
    let mut layoutEx: *mut _DRIVE_LAYOUT_INFORMATION_EX = core::ptr::null_mut();
    core::ptr::copy_nonoverlapping(
        layoutEx as *const u8,
        (*Irp).AssociatedIrp.SystemBuffer as *mut u8,
        size,
    );
    core::ptr::copy_nonoverlapping(h as *const HDR as *const u8, out, (*h).HeaderSize as usize);
}
pub unsafe fn g(a: *const ENTRY, b: *mut ENTRY, OldListSize: u32) {
    core::ptr::copy_nonoverlapping(a, b, OldListSize as usize);
}
"""

# scan_noop_goto. Seeded from setuplib's ParseArcName (2026-10-07): `goto Quit;` became a
# labeled block holding only its own break. GOOD: the label spans the skipped code.
_NOOPGOTO_BAD = """\
pub unsafe fn f(ramdisk: bool) -> i32 {
    if ramdisk {
        'quit: {
            break 'quit;
        }
    }
    parse_controller()
}
"""
_NOOPGOTO_GOOD = """\
// The fix replaced `'quit: { break 'quit; }` with a block that spans the parse.
pub unsafe fn f(ramdisk: bool) -> i32 {
    'quit: {
        if ramdisk {
            break 'quit;
        }
        parse_controller();
    }
    0
}
"""

# The inline comments are load-bearing. tree-sitter makes a comment a CHILD of
# the argument list, so counting it as an argument shifts every positional index
# — the level check reads the comment (not DISPATCH_LEVEL) and the last-arg
# OldIrql lookup lands one slot early. Here that makes the scanner BLIND, so the
# positive control is the only thing that can catch it (an FP fixture cannot).
# Sibling incident, same root, opposite direction: scan_ob_refcount's fastfat FP.
_IRQL_BAD = """\
pub unsafe fn leaky(cond: bool) -> u32 {
    let mut old: u8 = 0;
    KeRaiseIrql(/* NewIrql */ DISPATCH_LEVEL, &mut old /* OldIrql */);
    if cond {
        return 1;  // early return LEAKS the raise
    }
    KeLowerIrql(old);
    0
}
"""
_IRQL_GOOD = """\
pub unsafe fn balanced(cond: bool) -> u32 {
    let mut old: u8 = 0;
    KeRaiseIrql(DISPATCH_LEVEL, &mut old);
    let rc = if cond { 1 } else { 0 };
    KeLowerIrql(old);
    rc
}
"""

# scan_extern_decl_drift. BAD carries both halves of what the tool compares:
# DEPTH (a `*` the def does not have) and WIDTH (the same indirection depth, a
# wider pointee). The width case IS fastfat's FatGetNextMcbEntry — an 8-byte
# store through a 4-byte out-param, which the depth-only tool could not see.
#
# The GOOD tree pins every shape that made this tool cry wolf. The first four
# took it from 2,682 findings to 10; adding width resolution added four more,
# and each of those is a rule whose removal would bury the real findings again:
# an alias spelled differently per island, a path-qualified alias, a use-rename,
# a #[link_name] decl naming a different symbol, `Option<Callback>` against the
# callback, a pointer passed as a pointer-width integer, a by-value parameter
# the callee reads NARROWER than it is passed, and a `type X = path::X`
# re-export — which normalises to `X -> X`, a cycle, and silently made
# `*mut c_void` and therefore PVOID undecidable everywhere.
_DECL_DRIFT_BAD_A = """\
pub type PIRP_CONTEXT = *mut IRP_CONTEXT;
pub type VBO = u32;
extern "system" {
    // One `*` too many: volinfo declared cachesup's FatUnpinRepinnedBcbs this way,
    // so the callee read a pointer-to-pointer as the struct itself.
    fn FatUnpinRepinnedBcbs(IrpContext: *mut PIRP_CONTEXT);
    // Same depth, WIDER pointee: the callee stores 8 bytes into the caller's
    // 4-byte VBO. Nothing about either signature looks wrong.
    fn FatGetNextMcbEntry(Vcb: *mut VCB, Vbo: *mut u64) -> u8;
    // By value, the callee reads 64 bits where 32 were passed — the top half is
    // whatever was in the register.
    fn MmAllocateMemoryWithType(Size: u32) -> *mut u8;
}
pub unsafe fn caller(mut ctx: PIRP_CONTEXT, v: *mut VCB) {
    let mut vbo: u64 = 0;
    FatUnpinRepinnedBcbs(&mut ctx);
    FatGetNextMcbEntry(v, &mut vbo);
    MmAllocateMemoryWithType(4);
}
"""
_DECL_DRIFT_BAD_B = """\
pub type VBO = u32;
#[no_mangle]
pub unsafe extern "system" fn FatUnpinRepinnedBcbs(_IrpContext: *mut IRP_CONTEXT) {}
#[no_mangle]
pub unsafe extern "system" fn FatGetNextMcbEntry(_Vcb: *mut VCB, Vbo: *mut VBO) -> u8 {
    *Vbo = 0;
    1
}
#[no_mangle]
pub unsafe extern "system" fn MmAllocateMemoryWithType(_Size: usize) -> *mut u8 {
    core::ptr::null_mut()
}
"""
_DECL_DRIFT_GOOD_A = """\
pub type VBO = u32;
pub type PKSPIN_LOCK = *mut u64;
pub type c_void = core::ffi::c_void;
pub type PVOID = *mut c_void;
pub type HWND = PVOID;
pub type DLGPROC = Option<unsafe extern "system" fn(a: u32) -> u32>;
pub type DRAWSTATEPROC = Option<unsafe extern "system" fn(b: u32) -> u32>;
use ntkrnl_sys::ddk::PKSPIN_LOCK as DdkPKSPIN_LOCK;
extern "system" {
    // Agrees with the def: same depth, spelled through an alias.
    fn FatGetNextMcbEntry(Vcb: *mut VCB, Vbo: *mut VBO) -> u8;
    // A use-rename is an alias too.
    fn ExfInsert(Lock: DdkPKSPIN_LOCK) -> u8;
    // A path-qualified alias is the same alias.
    fn MmDeleteVirtualMapping(Process: ntkrnl_sys::ddk::PEPROCESS) -> u8;
    // #[link_name] declares SOMETHING ELSE — never pair it with this def by ident.
    #[link_name = "Shell32RustCoCreateInitSF"]
    fn SHELL32_CoCreateInitSF(a: u32, b: u32) -> u32;
    // `Option<DLGPROC>` and `DLGPROC` are one pointer either way.
    fn DialogBoxIndirectParamA(Proc: Option<DLGPROC>) -> isize;
    // A handle passed as a pointer-width integer: same register, same bits.
    fn co_UserSetCapture(Wnd: isize) -> u8;
    // A callback parameter declared as a bare pointer: the typedef IS a pointer.
    fn DrawStateW(Cb: *mut c_void) -> u8;
    // The callee reads a subset of the bits the caller definitely set.
    fn FatDeleteDirent(Flag: BOOL) -> u8;
    // `*mut c_void` against PVOID — only resolvable if the c_void re-export
    // above is NOT recorded as an alias of itself.
    fn ExFreePool(P: *mut c_void);
}
pub unsafe fn caller(v: *mut VCB, l: DdkPKSPIN_LOCK, p: ntkrnl_sys::ddk::PEPROCESS) {
    let mut vbo: VBO = 0;
    FatGetNextMcbEntry(v, &mut vbo);
    ExfInsert(l);
    MmDeleteVirtualMapping(p);
    SHELL32_CoCreateInitSF(1, 2);
    DialogBoxIndirectParamA(None);
    co_UserSetCapture(0);
    DrawStateW(core::ptr::null_mut());
    FatDeleteDirent(0);
    ExFreePool(core::ptr::null_mut());
}
"""
_DECL_DRIFT_GOOD_B = """\
pub type PVOID = *mut core::ffi::c_void;
pub type HWND = PVOID;
pub type DLGPROC = Option<unsafe extern "system" fn(a: u32) -> u32>;
pub type DRAWSTATEPROC = Option<unsafe extern "system" fn(b: u32) -> u32>;
#[no_mangle]
pub unsafe extern "system" fn FatGetNextMcbEntry(_Vcb: *mut VCB, Vbo: *mut VBO) -> u8 {
    *Vbo = 0;
    1
}
#[no_mangle]
pub unsafe extern "system" fn ExfInsert(_Lock: PKSPIN_LOCK) -> u8 {
    0
}
#[no_mangle]
pub unsafe extern "system" fn MmDeleteVirtualMapping(_Process: PEPROCESS) -> u8 {
    0
}
#[no_mangle]
pub unsafe extern "system" fn SHELL32_CoCreateInitSF(_a: u32, _b: u32, _c: u32) -> u32 {
    0
}
#[no_mangle]
pub unsafe extern "system" fn DialogBoxIndirectParamA(_Proc: DLGPROC) -> isize {
    0
}
#[no_mangle]
pub unsafe extern "system" fn co_UserSetCapture(_Wnd: HWND) -> u8 {
    0
}
#[no_mangle]
pub unsafe extern "system" fn DrawStateW(_Cb: DRAWSTATEPROC) -> u8 {
    0
}
#[no_mangle]
pub unsafe extern "system" fn FatDeleteDirent(_Flag: BOOLEAN) -> u8 {
    0
}
#[no_mangle]
pub unsafe extern "system" fn ExFreePool(_P: PVOID) {}
"""

_OBREF_BAD = """\
pub unsafe fn leaky(cond: bool) -> u32 {
    ObReferenceObject(obj);
    if cond {
        return 1;  // early return LEAKS the reference
    }
    ObDereferenceObject(obj);
    0
}
"""
_OBREF_GOOD = """\
pub unsafe fn balanced(cond: bool) -> u32 {
    ObReferenceObject(obj);
    let rc = if cond { 1 } else { 0 };
    ObDereferenceObject(obj);
    rc
}

// fastfat's FatMarkHandle, 2026-07-29. The out-param of ObReferenceObjectByHandle
// is at a FIXED index, and tree-sitter puts an inline comment in the argument
// list — so `/* UserMode */` shifted the index by one and the scanner tracked
// the comment's own text, reporting a leak of a variable named `UserMode` on
// two paths that both dereference correctly.
pub unsafe fn balanced_with_inline_comment(h: HANDLE, cond: bool) -> u32 {
    let mut fo: *mut FILE_OBJECT = null_mut();
    let status = ObReferenceObjectByHandle(
        h,
        0,
        IoFileObjectType as *mut _,
        1, /* UserMode */
        &mut fo as *mut *mut FILE_OBJECT as *mut PVOID,
        null_mut(),
    );
    if !NT_SUCCESS(status) {
        return 1;
    }
    if cond {
        ObDereferenceObject(fo as *mut _);
        return 2;
    }
    ObDereferenceObject(fo as *mut _);
    0
}
"""

# scan_orphan_modules. The BAD case is the class itself; the GOOD case is doing
# double duty as a regression guard for the two walk defects that made the same
# tool call LIVE code dead (2026-07-25) — the direction that HIDES bugs, since
# verify_match_consts suppresses its findings in files this walk calls orphaned.
_ORPHAN_BAD_LIB = """\
pub mod live;
"""
_ORPHAN_BAD_LIVE = """\
pub fn live_fn() -> u32 { 1 }
"""
_ORPHAN_BAD_ORPHAN = """\
// Reached by no `mod` chain and carrying no banner — cargo never opens this file,
// so `cargo check` is green whatever is in it (the classpnp class_gap3.rs trap).
pub fn stranded() -> u32 { 2 }
"""
_ORPHAN_GOOD_LIB = """\
// The freeldr shape: a `/*` inside a LINE comment. Stripping block comments
// before line comments opens a phantom block comment here that swallows every
// `mod` below it — 53 of freeldr's 87, i.e. 42,750 lines of live bootloader
// reported as dead. (called from arch/*/multiboot.S asm)
pub mod live;
// `async` is a keyword since edition 2018, so ws2_32's translation of async.c
// can only be spelled with a raw identifier. Not matching `r#` orphaned 1,941
// live lines.
pub mod r#async;

/* The phantom comment above only reaches this far if something CLOSES it, and
   that closer is what makes the bug bite: an unterminated `/*` is harmless
   because the regex finds no match at all. A fixture without a later `*/`
   therefore passes under BOTH the broken and the fixed stripper — verified,
   and the reason this block is here rather than a tidier one-liner. */
"""
_ORPHAN_GOOD_ASYNC = """\
pub fn async_fn() -> u32 { 3 }
"""
_ORPHAN_GOOD_ORPHAN = """\
//! ORPHAN-BY-DESIGN: a park with its reason stated where the reader will see it.
//! This is what satisfies the gate — not the absence of orphans.
pub fn parked() -> u32 { 4 }
"""
_ORPHAN_CARGO = """\
[package]
name = "orphan-fixture"
version = "0.0.0"
edition = "2021"
"""

# scan_extern_arity. BAD is the classpnp shape that wrote to address 0x2. GOOD carries the
# two parse traps that produced wrong answers before the scanner was trusted: a comment
# INSIDE a parameter list, and an `->` inside a generic (whose `>` drove the nesting depth
# negative and hid every following top-level comma — 3,790 phantom findings).
_ARITY_CARGO = """\
[package]
name = "arity-fixture"
version = "0.0.0"
edition = "2021"
"""
_ARITY_BAD_LIB = """\
pub mod shim;
pub mod caller;
"""
_ARITY_BAD_SHIM = """\
#[no_mangle] pub unsafe extern "C" fn ScsiGetNextSenseDescriptorByType(
    _buf: *mut u8, _len: u32, _ty: u8, found: *mut u8,
) -> *mut u8 {
    if !found.is_null() { *found = 0; }
    core::ptr::null_mut()
}
"""
_ARITY_BAD_CALLER = """\
extern "C" {
    fn ScsiGetNextSenseDescriptorByType(
        start: *mut u8, start_len: u8, types: *const u8, type_count: u32,
        out_type: *mut u8, out_buf: *mut *mut u8, out_len: *mut u8,
    ) -> u8;
}
"""
_ARITY_GOOD_LIB = """\
pub mod shim;
pub mod caller;
"""
_ARITY_GOOD_SHIM = """\
#[no_mangle] pub unsafe extern "C" fn Matching(
    _a: *mut u8,
    _b: u8, // a comment INSIDE the parameter list — masked before counting
    _cb: Option<unsafe extern "system" fn(u32) -> u32>,
) -> u8 {
    0
}
"""
_ARITY_GOOD_CALLER = """\
extern "C" {
    fn Matching(
        a: *mut u8,
        b: u8, /* the other comment flavour, with an -> arrow in it */
        cb: Option<unsafe extern "system" fn(u32) -> u32>,
    ) -> u8;
}
"""

# msvcrt's printf `...` entry points are hand-transcribed from wcs.c into their own TU
# (stable Rust cannot va_start; left in wcs.c clang re-inlines the C engine into them).
# Nothing can grade them by execution — msvcrt's printf plumbing is only coherent where a
# va_list IS a pointer, which no SysV host is — so this scanner IS the check, and a blind
# one would be silent about a real printf bug. The BAD fixture is the exact class:
# `_snprintf_s_l` with its `len` and `count` arguments swapped, which compiles, links,
# boots, and truncates only for small counts.
_SHIM_WCS = """\
int WINAPIV _snprintf(char *str, size_t len, const char *format, ...)
{
    int retval;
    va_list valist;
    va_start(valist, format);
    retval = vsnprintf(str, len, format, valist);
    va_end(valist);
    return retval;
}

int WINAPIV _snprintf_s_l(char *str, size_t len, size_t count,
        const char *format, _locale_t locale, ...)
{
    int retval;
    va_list valist;
    va_start(valist, locale);
    retval = _vsnprintf_s_l(str, len, count, format, locale, valist);
    va_end(valist);
    return retval;
}
"""

_SHIM_GOOD = """\
int WINAPIV _snprintf(char *str, size_t len, const char *format, ...)
{
    int retval;
    va_list valist;
    va_start(valist, format);
    retval = _vsnprintf(str, len, format, valist);
    va_end(valist);
    return retval;
}

int WINAPIV _snprintf_s_l(char *str, size_t len, size_t count,
        const char *format, _locale_t locale, ...)
{
    int retval;
    va_list valist;
    va_start(valist, locale);
    retval = _vsnprintf_s_l(str, len, count, format, locale, valist);
    va_end(valist);
    return retval;
}
"""

_SHIM_BAD = _SHIM_GOOD.replace("_vsnprintf_s_l(str, len, count,", "_vsnprintf_s_l(str, count, len,")

# The macro the GOOD fixture relies on: wcs.c writes `vsnprintf`, the shim spells out
# `_vsnprintf`, and that is only an identity while stdio.h says so.
_SHIM_STDIO = "#define vsnprintf _vsnprintf\n"

# scan_type_alias_contradictions. Modelled on fastfat's VBO (task #46): the
# generated islands said ULONG32 (4) while dirsup.rs said LARGE_INTEGER (8), so an
# 8-byte store went through a 4-byte out-param on every file open. Both fixtures
# also carry the two FALSE-POSITIVE shapes, because those are what decide whether
# anyone trusts the lint: a `#[cfg]`-gated pointer-width pair (only one is ever
# compiled) and an associated type in two impls (differing per impl is the POINT).
# Both must stay silent in the BAD fixture too — a scanner that flags them would
# bury its one real finding in noise.
_ALIAS_FP = """\
#[cfg(target_pointer_width = "64")]
pub type UINTN = u64;
#[cfg(target_pointer_width = "32")]
pub type UINTN = u32;

trait Width { type Ch; }
impl Width for Narrow { type Ch = i8; }
impl Width for Wide { type Ch = u16; }
"""

_ALIAS_BAD_A = "pub type VBO = ULONG32;\n" + _ALIAS_FP
_ALIAS_BAD_B = "type VBO = LARGE_INTEGER;\n"
_ALIAS_GOOD_A = "pub type VBO = ULONG32;\n" + _ALIAS_FP
_ALIAS_GOOD_B = "use crate::types::VBO;\n"

# scan_mask_drift. Seeded from E21 (2026-08-01): NtOpenKey masked a bare 0x0100
# where the C masks ~KEY_WOW64_RES (0x0300), so KEY_WOW64_32KEY reached the object
# access check and every RegOpenKeyEx asking for it got ACCESS_DENIED — while the
# identical RegCreateKeyEx, which masks correctly, succeeded. The BAD fixture also
# carries the second shape from the same hunt: i386 KeFlushCurrentTb dropped its
# whole CR4.PGE branch, so there is no live mask of that target at all.
#
# The GOOD case pins the false positives an earlier version of this scanner
# reported, every one of which cost a hand-audit:
#   * the live spelling is usually `&= !(NAME as ULONG)`, not a bare `!NAME`;
#   * translation re-cases locals, so the C's `Cr4` is the Rust's `cr4`;
#   * a literal that MATCHES its named constant is correct, merely unnamed;
#   * `~` over a bare literal names no constant to check.
# It also pins the trap that made counting occurrences unusable: a fix's own
# explanatory comment QUOTES the C, so the C statement appears twice while the
# live code masks once. That must stay silent.
# scan_macro_fn_shadow. Seeded from shell32-rust 2026-08-08: the crate had the correct
# `#[macro_export] macro_rules! UNREFERENCED_PARAMETER` in win32.rs — its own comment citing
# the ud2/BUGCHECK class — and two modules carried an empty `fn` shadow anyway, because both
# are declared BEFORE win32 in lib.rs and macro_rules! textual scoping only runs forward.
# The GOOD case pins the two ways this scanner must NOT fire, because a false positive here
# is a lint you cannot satisfy by doing the right thing:
#   * a same-named `fn` with a REAL body is an ordinary inline helper, not a shadow
#     (shell32-rust's `pub fn LOWORD(l: DWORD) -> WORD { (l & 0xFFFF) as WORD }`);
#   * importing the macro and calling it with `!` is the FIX, and must come back clean.
_MACROSHADOW_BAD = """\
#[macro_export]
macro_rules! UNREFERENCED_PARAMETER {
    ($($arg:tt)*) => {{}};
}

#[inline] fn UNREFERENCED_PARAMETER<T>(_: T) {}

pub unsafe fn CRecycleBin_Parse(pbc: *mut u8) {
    UNREFERENCED_PARAMETER(pbc);
}
"""

_MACROSHADOW_GOOD = """\
#[macro_export]
macro_rules! UNREFERENCED_PARAMETER {
    ($($arg:tt)*) => {{}};
}

// A real body is a helper, not a barrier — this must stay silent.
#[inline]
pub fn LOWORD(l: u32) -> u16 {
    (l & 0xFFFF) as u16
}

pub unsafe fn CRecycleBin_Parse(pbc: *mut u8) {
    UNREFERENCED_PARAMETER!(pbc);
}
"""

# The DDK case: UNREFERENCED_PARAMETER is a macro in every DDK header, so an extern
# declaration of it is a finding with no in-crate macro_rules! (cdfs, fastfat and cdrom
# declared it in 30 files, resolved by whichever crate exported a no-op, 2026-10-09).
_MACROSHADOW_DDK_BAD = """\
extern "C" {
    fn UNREFERENCED_PARAMETER(param: *mut core::ffi::c_void);
}

pub unsafe fn CdCommonClose(IrpContext: *mut u8) {
    UNREFERENCED_PARAMETER(IrpContext as *mut core::ffi::c_void);
}
"""

_MACROSHADOW_DDK_GOOD = """\
macro_rules! UNREFERENCED_PARAMETER {
    ($($p:expr),* $(,)?) => {{ $( let _ = $p; )* }};
}

pub unsafe fn CdCommonClose(IrpContext: *mut u8) {
    UNREFERENCED_PARAMETER!(IrpContext);
}
"""

_MASKDRIFT_BAD = """\
const KEY_WOW64_RES: ACCESS_MASK = 0x00000300;
const CR4_PGE: ULONG = 0x00000080;

pub unsafe fn NtOpenKey(DesiredAccess: u32) -> u32 {
    let mut DesiredAccess = DesiredAccess & !0x0100u32;
    DesiredAccess
}

pub unsafe fn KeFlushCurrentTb() {
    let cr3 = readcr3();
    writecr3(cr3);
}

//     DesiredAccess &= ~KEY_WOW64_RES;
//     Cr4 = __readcr4();
//     __writecr4(Cr4 & ~CR4_PGE);
"""
_MASKDRIFT_GOOD = """\
const KEY_WOW64_RES: ACCESS_MASK = 0x00000300;
const CR4_PGE: ULONG = 0x00000080;
const MEM_EXECUTE_OPTION_VALID_FLAGS: u32 = 0x3F;

pub unsafe fn NtOpenKey(DesiredAccess: u32) -> u32 {
    // C: `DesiredAccess &= ~KEY_WOW64_RES;` — quoted here on purpose. An
    // occurrence-counting rule reads this as a second C mask and reports a drop.
    let mut DesiredAccess = DesiredAccess & !KEY_WOW64_RES;
    DesiredAccess
}

pub unsafe fn KeFlushCurrentTb() {
    let cr4: ULONG = readcr4();
    writecr4(cr4 & !CR4_PGE);
}

pub unsafe fn DC_vPrepareDCsForBlit(dc: &mut DC) {
    dc.flags &= !(DC_DIRTY_RAO as ULONG);
}

pub unsafe fn MiValidateExecuteOptions(ExecuteOptions: u32) -> bool {
    (ExecuteOptions & !MEM_EXECUTE_OPTION_VALID_FLAGS) != 0
}

pub unsafe fn MiAlignDown(Address: usize) -> usize {
    Address & !0xFFF
}

//     DesiredAccess &= ~KEY_WOW64_RES;
//     Cr4 = __readcr4();
//     __writecr4(Cr4 & ~CR4_PGE);
//     pdc->flags &= ~DC_DIRTY_RAO;
//     if (ExecuteOptions & ~MEM_EXECUTE_OPTION_VALID_FLAGS)
//     Address &= ~0xFFF;
"""

# scan_dropped_prints. Seeded from CmpLinkKeyToHive (task #76, 2026-08-02): three
# failure returns, upstream prints on each, all three dropped — so when
# \\REGISTRY\\USER\\S-1-5-18 did not appear there was no signal anywhere, and the
# #73 hunt spent two build+boot cycles establishing what one grep would have
# given free. The BAD fixture also carries the NOOP shape from the same sweep
# (cmlib's `unsafe fn DPRINT1(_fmt) {}`), which is worse than a missing print
# because it reads as covered.
#
# The GOOD case pins every false positive that cost this scanner precision, each
# found by shipping it wrong first:
#   * the wrapper/_impl split — 1490 functions tree-wide keep the prints in the
#     body, so exact-name pairing calls every wrapper silent (143 false hits);
#   * `rtl_string_cb_printf_w!` formats into a BUFFER and matched a "contains
#     print" heuristic, hiding three real drops in CmpCreateControlSet;
#   * DPRINT/TRACE/WARN are compiled out or off by default upstream, so dropping
#     them loses nothing and flagging them would triple the harvest with nothing
#     behind it;
#   * a bare `FIXME(...)`/`ERR(...)` call IS the wine debug channel, not a stub;
#   * a C function with no live Rust counterpart is untranslated, not silent.
_DROPPEDPRINT_BAD = """\
unsafe fn DPRINT1(_format: *const i8) {}

pub unsafe fn CmpLinkKeyToHive(LinkKeyName: PCWSTR) -> u8 {
    if !NT_SUCCESS(Status) { return 0u8; }
    if Disposition != REG_CREATED_NEW_KEY { return 0u8; }
    1u8
}

// BOOLEAN
// CmpLinkKeyToHive(PCWSTR LinkKeyName)
// {
//     if (!NT_SUCCESS(Status))
//     {
//         DPRINT1("couldn't create %S, Status = 0x%lx\\n", LinkKeyName, Status);
//         return FALSE;
//     }
//     if (Disposition != REG_CREATED_NEW_KEY)
//     {
//         DPRINT1("%S already exists!\\n", LinkKeyName);
//         return FALSE;
//     }
//     return TRUE;
// }
"""
_DROPPEDPRINT_GOOD = """\
unsafe extern "C" { fn FIXME(fmt: *const i8, ...); }

pub unsafe fn CmpLinkKeyToHive(LinkKeyName: PCWSTR) -> u8 {
    if !NT_SUCCESS(Status) {
        crate::dbg_print!(b"couldn't create %S, Status = 0x%lx\\n\\0", LinkKeyName, Status);
        return 0u8;
    }
    if Disposition != REG_CREATED_NEW_KEY {
        crate::dbg_print!(b"%S already exists!\\n\\0", LinkKeyName);
        return 0u8;
    }
    1u8
}

pub unsafe extern "C" fn GdiSelectVisRgn(a: u32) { GdiSelectVisRgnImpl(a) }
unsafe fn GdiSelectVisRgnImpl(a: u32) {
    if a == 0 { crate::dbg_print!(b"no region\\n\\0"); }
}

pub unsafe fn CmpCreateControlSet(a: u32) -> u8 {
    if a == 0 {
        crate::dbg_print!(b"Failed to create ControlSet001\\n\\0");
        crate::rtl_string_cb_printf_w!(buf, 8, w!("CONTROLSET%03ld"));
        return 0u8;
    }
    1u8
}

pub unsafe fn RegisterCMMA(id: u32) -> i32 {
    FIXME(b"stub\\0".as_ptr() as *const i8);
    0
}

pub unsafe fn CmpQuiet(a: u32) -> u8 { if a == 0 { return 0u8; } 1u8 }

// BOOLEAN
// CmpLinkKeyToHive(PCWSTR LinkKeyName)
// {
//     if (!NT_SUCCESS(Status))
//     {
//         DPRINT1("couldn't create %S, Status = 0x%lx\\n", LinkKeyName, Status);
//         return FALSE;
//     }
//     if (Disposition != REG_CREATED_NEW_KEY)
//     {
//         DPRINT1("%S already exists!\\n", LinkKeyName);
//         return FALSE;
//     }
//     return TRUE;
// }
//
// VOID GdiSelectVisRgn(ULONG a)
// {
//     if (!a) { DPRINT1("no region\\n"); }
// }
//
// BOOLEAN CmpCreateControlSet(ULONG a)
// {
//     if (!a) { DPRINT1("Failed to create ControlSet001\\n"); return FALSE; }
//     return TRUE;
// }
//
// LONG RegisterCMMA(ULONG id)
// {
//     FIXME("stub\\n");
//     return 0;
// }
//
// BOOLEAN CmpQuiet(ULONG a)
// {
//     if (!a) { DPRINT("quiet\\n"); TRACE("quiet\\n"); WARN("quiet\\n"); return FALSE; }
//     return TRUE;
// }
//
// BOOLEAN CmpNotTranslatedHere(ULONG a)
// {
//     if (!a) { DPRINT1("no live counterpart\\n"); return FALSE; }
//     return TRUE;
// }
"""

# vendored_registry (tools/vendored.py). The bug it exists to catch is a vendored library
# arriving in dll/3rdparty or sdk/lib/3rdparty with no vendor.yaml entry — it then silently
# joins the "C we owe a translation" denominator, and nothing anywhere says so. BAD is a
# container holding one registered tree and one that is not; GOOD registers both.
#
# The stamp text is FORMATTED FROM THE TOOL'S OWN TEMPLATE rather than pasted, because a
# hand-copied stamp would make this control fail the day the template gains a line — a
# false alarm about the fixture rather than about the scanner.
_VENDOR_STAMP = vendored._STAMP_TEMPLATE.format(
    name="Known", upstream="http://example.invalid/", license="MIT"
)
_VENDOR_STAMP_2 = vendored._STAMP_TEMPLATE.format(
    name="Surprise", upstream="http://example.invalid/", license="MIT"
)
# `license_note` is present because a tree that CLAIMS a licence must be able to point
# at the grant (vendored.check). It is not what this control tests — it just keeps the
# fixture a valid registry, so a failure here means the scanner, not the fixture.
_VENDOR_TREE = """\
  - path: libs/known
    name: Known
    upstream: http://example.invalid/
    license: MIT
    license_note: fixture tree; no grant shipped
    reason: a registered vendored tree
"""
_VENDOR_BAD_YAML = "containers: [libs]\ntrees:\n" + _VENDOR_TREE
_VENDOR_GOOD_YAML = (
    _VENDOR_BAD_YAML
    + """\
  - path: libs/surprise
    name: Surprise
    upstream: http://example.invalid/
    license: MIT
    license_note: fixture tree; no grant shipped
    reason: the library that used to arrive unnoticed
"""
)

# scan_raising_probes. Seeded from ex-rust NtAllocateLocallyUniqueId (2026-10-04): the
# probe was kept, but it was the raising export, so a bad pointer from user mode was
# an unhandled exception. GOOD is the Result probe, plus the two spellings that must
# NOT fire: a qualified call (the raising C-ABI re-export) and an extern declaration.
_RAISINGPROBE_BAD = """
extern "system" {
    fn ProbeForWrite(Address: PVOID, Length: usize, Alignment: usize);
}
pub unsafe extern "system" fn NtAllocateLocallyUniqueId(LocallyUniqueId: *mut LUID) -> NTSTATUS {
    if ExGetPreviousMode() != 0 {
        ProbeForWrite(LocallyUniqueId as PVOID, core::mem::size_of::<LUID>(), 4);
    }
    STATUS_SUCCESS
}
"""
_RAISINGPROBE_GOOD = """
extern "system" {
    fn ProbeForWrite(Address: PVOID, Length: usize, Alignment: usize);
}
pub unsafe extern "C" fn ProbeForWriteUlong(address: *mut ULONG) {
    ntkrnl_sys::inline::common::ProbeForWriteUlong(address)
}
pub unsafe extern "system" fn NtAllocateLocallyUniqueId(LocallyUniqueId: *mut LUID) -> NTSTATUS {
    if ExGetPreviousMode() != 0 {
        // ProbeForWrite(LocallyUniqueId, sizeof(LUID), sizeof(ULONG));
        let probed = ntkrnl_sys::probe::probe_user_buffer(LocallyUniqueId as PVOID, 8, 4, 1);
        if let Err(status) = probed {
            return status;
        }
    }
    STATUS_SUCCESS
}
"""

# The MDL half of the same class: MmProbeAndLockPages raises, and a path-qualified
# call is still a call (win32k shipped `ntkrnl_sys::ddk::MmProbeAndLockPages(..)`).
# GOOD pins both ways out: the status form, and a call inside a real SEH frame.
_RAISINGMDL_BAD = """
pub unsafe extern "C" fn HackSecureVirtualMemory(pmdl: PMDL) -> NTSTATUS {
    ntkrnl_sys::ddk::MmProbeAndLockPages(pmdl, 1i8, 0);
    STATUS_SUCCESS
}
"""
_RAISINGMDL_GOOD = """
extern "system" {
    fn MmProbeAndLockPages(Mdl: PMDL, AccessMode: i8, Operation: u32);
}
pub unsafe extern "C" fn HackSecureVirtualMemory(pmdl: PMDL) -> NTSTATUS {
    let status = ntkrnl_sys::probe::MmTryProbeAndLockPages(pmdl, 1i8, 0);
    if status < 0 {
        return status;
    }
    match ntkrnl_sys::seh::try_except(
        &mut (),
        |_| {
            MmProbeAndLockPages(pmdl, 0i8, 1);
        },
        |_, _| 1,
    ) {
        Ok(()) => STATUS_SUCCESS,
        Err(code) => code,
    }
}
"""

# scan_raw_user_access: the store after the probe. BAD writes the caller's handle with
# a plain deref; GOOD does the same through write_back, and computing a field's
# address (addr_of_mut!) is not an access.
_RAWUSER_BAD = """
pub unsafe extern "system" fn NtOpenKeyedEvent(OutHandle: PHANDLE, Access: ULONG) -> NTSTATUS {
    let OutHandle = opaque_ptr(OutHandle);
    probe_write_generic(OutHandle, 1, 1)?;
    *OutHandle = core::ptr::null_mut();
    STATUS_SUCCESS
}
"""
_RAWUSER_GOOD = """
pub unsafe extern "system" fn NtOpenKeyedEvent(OutHandle: PHANDLE, Info: PIO_STATUS) -> NTSTATUS {
    let OutHandle = opaque_ptr(OutHandle);
    probe_write_generic(OutHandle, 1, 1)?;
    let _ = write_back(OutHandle, core::ptr::null_mut());
    let _ = write_back(core::ptr::addr_of_mut!((*Info).Information), 0);
    STATUS_SUCCESS
}
"""


# scan_double_fetch: the SAME user address captured twice on one path. BAD validates
# a length on the first read_back and sizes the copy from a second — the TOCTOU a
# thread on another CPU races. GOOD captures once and uses the kernel copy for both.
_DBLFETCH_BAD = """
pub unsafe extern "system" fn NtThing(P: *mut _UNICODE_STRING, Mode: KPROCESSOR_MODE) -> NTSTATUS {
    let hdr = match read_back(P) { Ok(v) => v, Err(s) => return s };
    if hdr.Length > limit { return STATUS_INVALID_PARAMETER; }
    let again = match read_back(P) { Ok(v) => v, Err(s) => return s };
    let _ = safe_copy_raw(dst, again.Buffer as *const _, again.Length as usize);
    STATUS_SUCCESS
}
"""
_DBLFETCH_GOOD = """
pub unsafe extern "system" fn NtThing(P: *mut _UNICODE_STRING, Mode: KPROCESSOR_MODE) -> NTSTATUS {
    let hdr = match read_back(P) { Ok(v) => v, Err(s) => return s };
    if hdr.Length > limit { return STATUS_INVALID_PARAMETER; }
    let _ = safe_copy_raw(dst, hdr.Buffer as *const _, hdr.Length as usize);
    STATUS_SUCCESS
}
"""


# scan_safe_probe_deref: a user pointer range-probed and then touched RAW. Seeded from
# ks.sys's KsFastPropertyHandler (2026-10). BAD exercises the Ks* suffix anchor and the
# trusted-kernel-arm skip: the Mode==0 copy must stay quiet, while the UserMode arm's
# raw copy_nonoverlapping after the range-only probe is the any-process BUGCHECK. GOOD
# keeps the probe for its range check and routes the copy through the fault-tolerant
# safe_copy_raw.
_SAFEPROBE_BAD = """
pub unsafe fn KsFastPropertyHandler(Property: *const KSPROPERTY, Mode: i8) -> BOOLEAN {
    let mut PropRequest: KSPROPERTY = core::mem::zeroed();
    let dst = &mut PropRequest as *mut KSPROPERTY as *mut u8;
    if Mode == 0i8 {
        core::ptr::copy_nonoverlapping(Property as *const u8, dst, 24);
    } else {
        if !NT_SUCCESS(KsSafeProbeForRead(Property as *const c_void, 24, 1)) { return FALSE; }
        core::ptr::copy_nonoverlapping(Property as *const u8, dst, 24);
    }
    TRUE
}
"""
_SAFEPROBE_GOOD = """
pub unsafe fn KsFastPropertyHandler(Property: *const KSPROPERTY, Mode: i8) -> BOOLEAN {
    let mut PropRequest: KSPROPERTY = core::mem::zeroed();
    let dst = &mut PropRequest as *mut KSPROPERTY;
    if Mode == 0i8 {
        core::ptr::copy_nonoverlapping(Property as *const u8, dst as *mut u8, 24);
    } else {
        if !NT_SUCCESS(KsSafeProbeForRead(Property as *const c_void, 24, 1)) { return FALSE; }
        if ntkrnl_sys::probe::safe_copy_raw(
            dst as *mut c_void, Property as *const c_void, 24,
        ).is_err() { return FALSE; }
    }
    TRUE
}
"""


# scan_dropped_seh_pairs. The LPC shape: the C is cohab-flipped OUT of the build
# (commented in the CMake source list) and a separate .rs took over under
# #[no_mangle], so the two files are never in the same place and the inline
# scanner above is structurally blind to it. BAD keeps the probe and loses the
# handler; GOOD routes the same probe through the validate-first substrate. The
# GOOD half also pins the filter that matters most: it is the presence of a
# CATCH idiom that clears a pair, not the absence of a probe.
_SEHPAIR_CMAKE = """
list(APPEND SOURCE
    #${REACTOS_SOURCE_DIR}/ntoskrnl/lpc/reply.c
)
"""
_SEHPAIR_C = """
NTSTATUS NtReplyPort(HANDLE PortHandle, PPORT_MESSAGE ReplyMessage)
{
    if (PreviousMode != KernelMode)
    {
        _SEH2_TRY
        {
            ProbeForRead(ReplyMessage, sizeof(*ReplyMessage), sizeof(ULONG));
            Captured = *(volatile PORT_MESSAGE*)ReplyMessage;
        }
        _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
        {
            _SEH2_YIELD(return _SEH2_GetExceptionCode());
        }
        _SEH2_END;
    }
    return STATUS_SUCCESS;
}
"""
_SEHPAIR_BAD_RS = """
#[no_mangle]
pub unsafe extern "system" fn NtReplyPort(ReplyMessage: PPORT_MESSAGE) -> NTSTATUS {
    if previous_mode != 0i8 {
        ProbeForRead(ReplyMessage as PVOID, core::mem::size_of::<PORT_MESSAGE>(), 4);
        let captured = *(ReplyMessage as *const PORT_MESSAGE);
    }
    STATUS_SUCCESS
}
"""
_SEHPAIR_GOOD_RS = """
#[no_mangle]
pub unsafe extern "system" fn NtReplyPort(ReplyMessage: PPORT_MESSAGE) -> NTSTATUS {
    if previous_mode != 0i8 {
        let captured = match ntkrnl_sys::probe::probe_read_generic::<PORT_MESSAGE>(
            ReplyMessage as *const PORT_MESSAGE, 4, previous_mode,
        ) {
            Ok(v) => v,
            Err(st) => return st,
        };
    }
    STATUS_SUCCESS
}
"""

# scan_dropped_probes. The NtSetValueKey shape (#79): the C probes Data inside one
# _SEH2_TRY and copies it inside a second, both regions dropped, leaving a bare
# `Status = STATUS_SUCCESS` where the bounds check belongs. The GOOD half proves the
# scanner clears once validation is restored through the substrate — including the
# turbofish spelling, which an earlier revision of the call regex could not see.
_DROPPEDPROBE_BAD = """
pub unsafe fn NtSetValueKey(Data: PVOID, DataSize: ULONG) -> NTSTATUS {
    let mut Status = STATUS_SUCCESS;
    core::ptr::copy_nonoverlapping(Data as *const u8, DataCopy as *mut u8, DataSize as usize);
    Status
}
// NTSTATUS NtSetValueKey(PVOID Data, ULONG DataSize)
// {
//     _SEH2_TRY { ProbeForRead(Data, DataSize, 1); } _SEH2_END;
//     RtlCopyMemory(DataCopy, Data, DataSize);
// }
"""

_DROPPEDPROBE_GOOD = """
pub unsafe fn NtSetValueKey(Data: PVOID, DataSize: ULONG) -> NTSTATUS {
    probe_user_buffer(Data as *const c_void, DataSize as usize, 1, PreviousMode)?;
    let _hdr = probe_read_user::<u32>(Data as *const u32)?;
    core::ptr::copy_nonoverlapping(Data as *const u8, DataCopy as *mut u8, DataSize as usize);
    STATUS_SUCCESS
}
// NTSTATUS NtSetValueKey(PVOID Data, ULONG DataSize)
// {
//     _SEH2_TRY { ProbeForRead(Data, DataSize, 1); } _SEH2_END;
//     RtlCopyMemory(DataCopy, Data, DataSize);
// }
// The write-side substrate counts too: IopCreateFile's ProbeForWriteHandle became
// probe_write_generic (2026-10-04), and the scanner first reported it as dropped.
pub unsafe fn NtOpenSection(SectionHandle: *mut HANDLE) -> NTSTATUS {
    if let Err(status) = ntkrnl_sys::probe::probe_write_generic(SectionHandle, 1, PreviousMode) {
        return status;
    }
    *SectionHandle = Handle;
    STATUS_SUCCESS
}
// NTSTATUS NtOpenSection(PHANDLE SectionHandle)
// {
//     _SEH2_TRY { ProbeForWriteHandle(SectionHandle); } _SEH2_END;
//     *SectionHandle = Handle;
// }
"""

# scan_dropped_asserts. Seeded from task #39, 2026-09-06: MI_MAKE_HARDWARE_PTE_USER
# is a FORCEINLINE in miarm.h whose first four statements are asserts ("check that
# we are not setting valid a page that should not be"), and BOTH hand-written Rust
# bridges shipped zero of them. On x86 the missing precondition is invisible; on
# arm64 MmProtectToPteMask is the only source of the L3 descriptor-type bit, so a
# no-access mask yields Valid=1 on a descriptor the MMU rejects and the machine
# stops with no bugcheck. The GOOD case pins the two ways this scanner could go
# noisy: an assert QUOTED in a trailing C comment is not one that runs (rustconv
# parks the original C there, so counting it would certify the whole translated
# population), and a cfg-split twin that legitimately checks less must not report
# while its sibling still carries the assert.
_DROPPED_ASSERT_H = """
FORCEINLINE
VOID
MI_MAKE_HARDWARE_PTE_USER(IN PMMPTE NewPte, IN ULONG_PTR ProtectionMask)
{
    /* Check that we are not setting valid a page that should not be */
    ASSERT(ProtectionMask & MM_PROTECT_ACCESS);
    ASSERT((ProtectionMask & MM_PROTECT_SPECIAL) != MM_GUARDPAGE);
    NewPte->u.Hard.Valid = TRUE;
}
"""

_DROPPED_ASSERT_BAD = """
pub unsafe fn MI_MAKE_HARDWARE_PTE_USER(new_pte: *mut MMPTE, mask: usize) {
    // ASSERT(ProtectionMask & MM_PROTECT_ACCESS);
    (*new_pte).set_valid(true);
}
"""

_DROPPED_ASSERT_GOOD = """
#[cfg(target_arch = "aarch64")]
pub unsafe fn MI_MAKE_HARDWARE_PTE_USER(new_pte: *mut MMPTE, mask: usize) {
    ASSERT!(mask & MM_PROTECT_ACCESS != 0);
    ASSERT!(mask & MM_PROTECT_SPECIAL != MM_GUARDPAGE);
    (*new_pte).set_valid(true);
}

#[cfg(not(target_arch = "aarch64"))]
pub unsafe fn MI_MAKE_HARDWARE_PTE_USER(new_pte: *mut MMPTE, mask: usize) {
    (*new_pte).set_valid(true);
}
"""


# scan_unpruned_walk. Seeded from the `source-early` move (2026-09-06): six audited
# scanners enumerated Rust sources with `rglob("*.rs")` and dropped build output with a
# post-filter, which is too late by construction — rglob has already descended into
# sdk/lib/rust/target. Run beside the builds instead of after them, cargo deleting a
# directory underneath raised FileNotFoundError out of the generator and the gate
# reported `lint:source-early: NEW lint findings (exit 1)` with no findings in it.
# The GOOD case pins the ways this scanner must NOT fire, all of which a first draft got
# wrong: the source_files() spelling that is the fix, a recursive walk that crosses no
# mutable tree, a line carrying the explicit opt-out marker that the discriminating
# control test needs, and the pruned build-dir walk.
# The BUILD-dir half was added 2026-09-13 after three tools were found walking a build
# tree with a post-filter (scan_ud2, scan_self_recursive, scan_flex_array_panic) — none
# of them a Rust walk, so the original rule could not see any of them. Note the two
# halves of the GOOD non-firing case: the pattern alone is not the finding, the pattern
# rooted at a mutable tree is.
_UNPRUNED_BAD = """\
from pathlib import Path


def collect(root: Path):
    for p in root.rglob("*.rs"):
        if "/target/" in str(p):
            continue
        yield p


def collect_other(root: Path):
    for p in root.glob("**/*.rs"):
        yield p


def find_lib(build: Path, want: str):
    # The BUILD-dir half of the class: not a Rust walk at all, and the post-filter
    # names the very tree the descent must not enter.
    for p in build.rglob(want):
        if "-target/" not in str(p):
            return p
    return None
"""
_UNPRUNED_GOOD = """\
import os
from pathlib import Path

from source_walk import source_files


def collect(root: Path):
    yield from source_files(root)


def collect_pyfiles(root: Path):
    # Not a Rust walk and not rooted at a build dir, so it crosses no mutable tree
    # and is not this lint's business. Both halves of that matter: the same spelling
    # rooted at a BUILD dir is a finding (see find_lib in the bad fixture).
    yield from root.rglob("*.py")


def find_lib(build: Path, want: str):
    # Pruned during the descent, so the churning tree is never entered.
    for dirpath, dirnames, filenames in os.walk(build):
        dirnames[:] = [d for d in dirnames if not d.endswith("-target")]
        if want in filenames:
            return Path(dirpath) / want
    return None


def deliberate_control(root: Path):
    return root.rglob("*.rs")  # unpruned-walk: intentional
"""

# scan_com_double_release. Seeded from CDefView 2026-09-19: `CComPtr<IEnumIDList>`
# lowered to a raw pointer plus a CppComPtrGuard, with the explicit Release() calls
# ALSO kept, so every FillList released twice and the guard then called through a
# dangling vtable. arm64 died on it at once; amd64 and i386 ran the same code and
# passed the 91-test conformance sweep three times. The GOOD case pins the three
# spellings that are correct and must not be reported: release-then-null,
# release-then-reassign (a hand-over-hand walk), and a release with no guard at all.
_COMREL_BAD = """
pub unsafe fn FillList_body(this: *mut T) -> HRESULT {
    let mut pEnum: *mut IEnumIDList = core::ptr::null_mut();
    let _pEnum_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pEnum));
    if !pEnum.is_null() {
        ((*(*pEnum).lpVtbl).Release)(pEnum);
    }
    return S_OK;
}
"""

_COMREL_GOOD = """
pub unsafe fn Exec_body(this: *mut T) -> HRESULT {
    let mut pStream: *mut IStream = core::ptr::null_mut();
    let _pStream_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(pStream));
    if !pStream.is_null() {
        ((*(*pStream).lpVtbl).Release)(pStream);
        pStream = core::ptr::null_mut();
    }
    return S_OK;
}

pub unsafe fn IsSubMenuParent_body(hwnd: HWND) -> BOOL {
    let _popup_cpp_com_guard = CppComPtrGuard::new(core::ptr::addr_of_mut!(popup));
    while !popup.is_null() {
        ((*(*popup).lpVtbl).Release)(popup);
        popup = next;
    }
    FALSE
}

pub unsafe fn SaveViewState_body(this: *mut T) -> HRESULT {
    let mut pPB: *mut IPropertyBag = core::ptr::null_mut();
    ((*(*pPB).lpVtbl).Release)(pPB);
    return S_OK;
}
"""


# scan_duplicate_symbols. 88b04bf7f86: reviving an orphan-cfg'd empty Rust stub put a
# second i386 `@RtlPrefetchMemoryNonTemporal@8` in the crate whose global_asm! already
# defines it. rustc can't see into the assembler and --allow-multiple-definition picked
# the stub: BUGCHECK 0x1E in kmtest RtlMemoryKM. The GOOD tree carries the three shapes
# that must stay quiet: the stub gated off x86, smp/not-smp feature twins, and a cdecl
# asm label beside a stdcall Rust fn of the same name (two different i386 symbols).
_DUP_CARGO = """\
[package]
name = "rtlk-rust"
version = "0.1.0"

[lib]
crate-type = ["staticlib"]
path = "src/lib.rs"

[features]
smp = []
"""
_DUP_ASM = """\
#[cfg(target_arch = "x86")]
core::arch::global_asm!(
    ".globl @RtlPrefetchMemoryNonTemporal@8",
    "@RtlPrefetchMemoryNonTemporal@8:",
    "    ret",
    ".globl _KeGetPcr",
    "_KeGetPcr:",
    "    ret",
);
"""
_DUP_BAD = {
    "rtlk-rust/Cargo.toml": _DUP_CARGO,
    "rtlk-rust/src/lib.rs": "mod prefetch_asm;\nmod misc;\n",
    "rtlk-rust/src/prefetch_asm.rs": _DUP_ASM,
    "rtlk-rust/src/misc.rs": """\
#[no_mangle]
pub unsafe extern "fastcall" fn RtlPrefetchMemoryNonTemporal(_Source: PVOID, _Length: SIZE_T) {}
""",
}
_DUP_GOOD = {
    "rtlk-rust/Cargo.toml": _DUP_CARGO,
    "rtlk-rust/src/lib.rs": (
        'mod prefetch_asm;\n#[cfg(not(target_arch = "x86"))]\nmod misc;\nmod lock;\n'
    ),
    "rtlk-rust/src/prefetch_asm.rs": _DUP_ASM,
    "rtlk-rust/src/misc.rs": """\
#[no_mangle]
pub unsafe extern "C" fn RtlPrefetchMemoryNonTemporal(_Source: PVOID, _Length: SIZE_T) {}
""",
    "rtlk-rust/src/lock.rs": """\
#[cfg(feature = "smp")]
#[no_mangle]
pub unsafe extern "fastcall" fn KxAcquireSpinLock(l: *mut usize) { spin(l) }
#[cfg(not(feature = "smp"))]
#[no_mangle]
pub unsafe extern "fastcall" fn KxAcquireSpinLock(_l: *mut usize) {}
#[no_mangle]
pub unsafe extern "system" fn KeGetPcr() -> usize { 0 }
""",
}


# scan_export_shadows. classpnp, 2026-10-07: `#[no_mangle] RtlInterlockedPopEntrySList`
# returning NULL beat the importlib, so every transfer-packet free list dropped its
# entries. The name is the FORWARD TARGET of `ExpInterlockedPopEntrySList`, not the
# export itself — the column the scanner must read. The GOOD tree keeps a marked
# header inline, a name the kernel does not export, and a crate without ntkrnl-sys.
_EXPORT_SHADOW_SPECS = {
    "ntoskrnl/ntoskrnl.spec": (
        "@ stdcall -arch=x86_64,arm64 ExpInterlockedPopEntrySList(ptr ptr)"
        " RtlInterlockedPopEntrySList\n"
        "@ stdcall KeInitializeSpinLock(ptr)\n"
    ),
    "hal/hal.spec": "@ extern KdComPortInUse\n",
    "ntkrnl-sys/Cargo.toml": '[package]\nname = "ntkrnl-sys"\nversion = "0.1.0"\n',
    "ntkrnl-sys/src/lib.rs": "",
}
_EXPORT_SHADOW_DRV_CARGO = """\
[package]
name = "drv-rust"
version = "0.1.0"

[lib]
crate-type = ["staticlib"]
path = "src/lib.rs"

[dependencies]
ntkrnl-sys = { path = "../ntkrnl-sys" }
"""
_EXPORT_SHADOW_BAD = {
    **_EXPORT_SHADOW_SPECS,
    "drv-rust/Cargo.toml": _EXPORT_SHADOW_DRV_CARGO,
    "drv-rust/src/lib.rs": """\
#[no_mangle]
pub unsafe extern "system" fn RtlInterlockedPopEntrySList(_h: PVOID) -> PVOID { null_mut() }
""",
}
_EXPORT_SHADOW_GOOD = {
    **_EXPORT_SHADOW_SPECS,
    "drv-rust/Cargo.toml": _EXPORT_SHADOW_DRV_CARGO,
    "drv-rust/src/lib.rs": """\
// nolint: export-shadow (wdm.h FORCEINLINE; the driver is expected to carry it)
#[no_mangle]
pub unsafe extern "C" fn KeInitializeSpinLock(l: *mut usize) { *l = 0; }
#[no_mangle]
pub unsafe extern "system" fn DrvPopEntry(_h: PVOID) -> PVOID { null_mut() }
""",
    "user-rust/Cargo.toml": _EXPORT_SHADOW_DRV_CARGO.replace("drv-rust", "user-rust").replace(
        '[dependencies]\nntkrnl-sys = { path = "../ntkrnl-sys" }\n', ""
    ),
    "user-rust/src/lib.rs": """\
#[no_mangle]
pub unsafe extern "system" fn RtlInterlockedPopEntrySList(_h: PVOID) -> PVOID { null_mut() }
""",
}


# dhcpcsvc, 2026-10-04: `(*ip).name` is a `[c_char; 256]`, passed by value to a variadic
# logger. i386 pushes the bytes, so `%s` dereferenced "nets". The good side keeps the
# `.as_ptr()` fix and a same-named POINTER field, which a name-only match would flag.
_VARIADIC_ARRAY_BAD = """\
pub struct interface_info { pub next: *mut interface_info, pub name: [c_char; 256] }
extern "C" { pub fn note(format: *const c_char, ...) -> c_int; }
unsafe fn send_discover(ipp: *mut c_void) {
    let ip = ipp as *mut interface_info;
    note(b"DHCPDISCOVER on %s\\0".as_ptr() as *const i8, (*ip).name);
}
"""
_VARIADIC_ARRAY_GOOD = """\
pub struct interface_info { pub next: *mut interface_info, pub name: [c_char; 256] }
pub struct universe { pub name: *const c_char }
extern "C" { pub fn note(format: *const c_char, ...) -> c_int; }
unsafe fn send_discover(ipp: *mut c_void, u: *mut universe) {
    let ip = ipp as *mut interface_info;
    note(b"DHCPDISCOVER on %s\\0".as_ptr() as *const i8, (*ip).name.as_ptr());
    note(b"%s\\0".as_ptr() as *const i8, (*u).name);
}
"""

# The bare-variable half (2026-10-10): sndrec32 passed `static mut str_mono: [u16; 10]` to
# `gprintf`, its alias of the variadic `_snwprintf`; i386 read "st" as the %s pointer.
_VARIADIC_ARRAY_BARE_BAD = """\
extern "C" { pub fn _snwprintf(b: *mut u16, n: usize, f: *const u16, ...) -> i32; }
pub use crate::prelude::_snwprintf as gprintf;
pub static mut str_mono: [u16; 10] = [0; 10];
pub static mut str_stereo: [u16; 10] = [0; 10];
unsafe fn paint(t: *mut u16, f: *const u16, two: bool) {
    gprintf(t, 100, f, if two { str_stereo } else { str_mono });
}
"""
_VARIADIC_ARRAY_BARE_GOOD = """\
extern "C" { pub fn _snwprintf(b: *mut u16, n: usize, f: *const u16, ...) -> i32; }
pub use crate::prelude::_snwprintf as gprintf;
pub static mut str_mono: [u16; 10] = [0; 10];
pub static mut scroll: [u8; 4] = [0; 4];
unsafe fn paint(t: *mut u16, f: *const u16, scroll: i32) {
    gprintf(t, 100, f, str_mono.as_ptr());
    gprintf(t, 100, f, scroll);
    /* gprintf(t, 100, f, str_mono) */
}
"""

# scan_marker_width. Seeded from dwrite-rust analyzer.rs (2026-12-10): the C's size_t marker
# `count = ~0u` stored at 32 bits but compared as `== !0` (usize::MAX), so it never matched.
_MARKER_BAD = """\
unsafe fn pick(f: *mut fallback) -> bool {
    (*f).data.count = !(0 as core::ffi::c_uint) as size_t;
    (*f).data.count == !0
}
"""
_MARKER_GOOD = """\
const SYSTEM_FALLBACK_COUNT: size_t = !0u32 as size_t;
unsafe fn pick(f: *mut fallback) -> bool {
    (*f).data.count = SYSTEM_FALLBACK_COUNT;
    (*f).data.count == SYSTEM_FALLBACK_COUNT
}
"""

# scan_procaddr_cconv. Seeded from udmihelp-rust InitializeAPI (2026-12-12): a WINAPI export
# looked up by name and typed `extern "C"`, so every i386 call left ESP 16 bytes off.
_PROCADDR_BAD = """\
unsafe fn init(h: HMODULE) {
    pGetSystemFirmwareTable = core::mem::transmute::<
        FARPROC,
        Option<unsafe extern "C" fn(DWORD, DWORD, PVOID, DWORD) -> UINT>,
    >(GetProcAddress(h, b"GetSystemFirmwareTable\\0".as_ptr() as LPCSTR));
}
"""
_PROCADDR_GOOD = """\
unsafe fn init(h: HMODULE) {
    pGetSystemFirmwareTable = core::mem::transmute::<
        FARPROC,
        Option<unsafe extern "system" fn(DWORD, DWORD, PVOID, DWORD) -> UINT>,
    >(GetProcAddress(h, b"GetSystemFirmwareTable\\0".as_ptr() as LPCSTR));
}
"""

# scan_byteptr_stride. Seeded from oleaut32 IRecordInfoImpl_RecordCopy (2026-10-04): the C's
# `((BYTE*)src_rec) + offset` translated through `*mut PBYTE`, an 8x stride.
_BYTEPTR_BAD = """\
unsafe fn copy(src_rec: *mut c_void, off: isize) -> *mut c_void {
    (src_rec as *mut PBYTE)
        .offset(off) as *mut c_void
}
"""
_BYTEPTR_GOOD = """\
unsafe fn copy(src_rec: *mut c_void, off: isize) -> *mut c_void {
    (src_rec as *mut BYTE).offset(off) as *mut c_void
}
"""

# scan_gmem_flags. Seeded from oleaut32 create_stream (2026-10-04): the C's GMEM_FIXED came
# out as HEAP_ZERO_MEMORY, which GlobalAlloc rejects.
_GMEM_BAD = """\
unsafe fn load(n: u32) -> HGLOBAL {
    GlobalAlloc(HEAP_ZERO_MEMORY, n as SIZE_T)
}
"""
_GMEM_GOOD = """\
unsafe fn load(n: u32) -> HGLOBAL {
    GlobalAlloc(GMEM_FIXED, n as SIZE_T)
}
"""

# scan_raw_bitfield. Seeded from atapi's AtaReqInformationalExceptionsControlModePage
# (2026-10-08): the page code passed as the WIDTH of a 1-byte bitfield unit, a panic.
_RAWBF_BAD = """\
unsafe fn page(p: *mut MODE_INFO_EXCEPTIONS) {
    (*p)._bitfield_1.set(0, 0x1C, 0x1C);
}
"""
_RAWBF_GOOD = """\
unsafe fn page(p: *mut MODE_INFO_EXCEPTIONS) {
    (*p).set_PageCode(0x1C);
}
"""

# scan_let_shadow. Seeded from freeldr EnumerateHarddisks (2026-10-04): C `DiskCount++`
# became a nested `let _DiskCount`, so the BIOS disk count stayed 0.
_SHADOW_BAD = """\
unsafe fn enumerate() -> u8 {
    let mut DiskCount: u8 = 0;
    while probe() {
        let _DiskCount = DiskCount + 1;
    }
    DiskCount
}
"""
_SHADOW_GOOD = """\
unsafe fn enumerate() -> u8 {
    let mut DiskCount: u8 = 0;
    while probe() {
        DiskCount += 1;
    }
    DiskCount
}
"""

# scan_winerror_consts. Seeded from oleaut32 olesys.rs (2026-10-05): the typelib error
# table held neighbours' values, so LoadTypeLib reported TYPE_E_AMBIGUOUSNAME.
_WINERR_BAD = """\
pub const TYPE_E_CANTLOADLIBRARY: HRESULT = 0x8002_802Cu32 as HRESULT;
"""
_WINERR_GOOD = """\
pub const TYPE_E_CANTLOADLIBRARY: HRESULT = 0x8002_9C4Au32 as HRESULT;
"""

# scan_list_walk_from_head. Seeded from rpcss IrotIsRunning (2026-10-11): the cursor
# started at the list head it stops at, so the walk ran zero times.
_LISTWALK_BAD = """\
unsafe fn find(data: u32) -> i32 {
    e = (core::ptr::addr_of_mut!(Table) as *mut u8)
        .sub(core::mem::offset_of!(item, entry)) as *mut item;
    while core::ptr::addr_of_mut!((*e).entry) != core::ptr::addr_of_mut!(Table) {
        e = ((*e).entry.next as *mut u8).sub(core::mem::offset_of!(item, entry)) as *mut item;
    }
    0
}
"""
_LISTWALK_GOOD = _LISTWALK_BAD.replace(
    "(core::ptr::addr_of_mut!(Table) as *mut u8)", "(Table.next as *mut u8)"
)

# scan_list_walk_cursor_after_loop. Seeded from rtl-threadpool timerqueue_thread_proc
# (2026-10-17): the re-arm walk left `other` at the LAST timer when none was later, so
# list_add_before put the timer one place early; the C's cursor ends at the head.
_LISTCURSOR_BAD = """\
unsafe fn rearm(t: *mut obj) {
    let head = core::ptr::addr_of_mut!(pending);
    let mut other: *mut obj = core::ptr::null_mut();
    let mut e = (*head).next;
    while e != head {
        other = (e as usize - core::mem::offset_of!(obj, entry)) as *mut obj;
        if (*t).timeout < (*other).timeout {
            break;
        }
        e = (*e).next;
    }
    list_add_before(core::ptr::addr_of_mut!((*other).entry), core::ptr::addr_of_mut!((*t).entry));
}
"""
_LISTCURSOR_GOOD = _LISTCURSOR_BAD.replace(
    "list_add_before(core::ptr::addr_of_mut!((*other).entry),", "list_add_before(e,"
)

# scan_dowhile_continue. Seeded from syssetup RegisterTypeLibraries (2026-10-04): a C
# do-while's `continue` re-ran the same INF line forever once translated to `loop`.
# scan_case_bitor_pattern. Seeded from comctl32 TREEVIEW_SelectItem (2026-10-09): C's
# `case TVGN_CARET|TVSI_NOSINGLEEXPAND:` is ONE value, the OR; the same text as a Rust
# arm is an or-pattern matching EITHER constant. The GOOD case is the faithful guard.
_CASE_BITOR_C = """\
switch (action) {
case TVGN_CARET|TVSI_NOSINGLEEXPAND:
    bSingleExpand = FALSE;
    break;
}
"""

_CASE_BITOR_BAD = """\
unsafe fn select(action: u32) {
    match action {
        TVGN_CARET | TVSI_NOSINGLEEXPAND => { single = 0; }
        _ => {}
    }
}
"""

_CASE_BITOR_GOOD = """\
unsafe fn select(action: u32) {
    match action {
        x if x == TVGN_CARET | TVSI_NOSINGLEEXPAND => { single = 0; }
        _ => {}
    }
}
"""

_DOWHILE_BAD = """\
unsafe fn register(ctx: *mut Ctx) {
    loop {
        if read_line(ctx) == 0 {
            continue;
        }
        if next_line(ctx) == 0 {
            break;
        }
    }
}
"""
_DOWHILE_GOOD = """\
unsafe fn register(ctx: *mut Ctx) {
    loop {
        'next: {
            if read_line(ctx) == 0 {
                break 'next;
            }
        }
        if next_line(ctx) == 0 {
            break;
        }
    }
}
"""


_FORMATLESS_PRINTF_BAD = """\
#[no_mangle]
pub unsafe extern "C" fn RtlStringCbPrintfW(d: *mut u16, cb: usize, fmt: *const u16) -> i32 {
    0
}
"""

# The fixed shapes: fixed slots replayed as a va_list, and a v-form taking one.
_FORMATLESS_PRINTF_GOOD = """\
#[no_mangle]
pub unsafe extern "C" fn KdIoPrintf(Format: *const i8, a0: usize, a1: usize) {}
#[no_mangle]
pub unsafe extern "C" fn _vsnwprintf(b: *mut u16, n: usize, fmt: *const u16, ap: *mut u8) {}
"""

_SWALLOWING_DEBUG_MACRO_BAD = """\
#[macro_export] macro_rules! DPRINT  { ($($arg:tt)*) => {{}}; }
"""
_SILENT_UNIMPLEMENTED_BAD = """\
#[macro_export] macro_rules! UNIMPLEMENTED { ($($arg:tt)*) => {{}}; }
fn f() { unimplemented!(); }
"""
_SILENT_UNIMPLEMENTED_GOOD = """\
#[macro_export] macro_rules! UNIMPLEMENTED { () => { ::win32macros_rust::UNIMPLEMENTED!() }; }
fn f() { UNIMPLEMENTED!(); }
"""
_STRING_LENGTH_BAD = """\
static mut NAME: UNICODE_STRING = UNICODE_STRING {
    Length: 6,
    MaximumLength: 8,
    Buffer: w!("Root").as_ptr() as *mut u16,
};
"""
_STRING_LENGTH_GOOD = _STRING_LENGTH_BAD.replace(" Length: 6", " Length: 8").replace(
    "MaximumLength: 8", "MaximumLength: 10"
)
_EXPORT_NAME_PREFIX_BAD = """\
#[export_name = "\\u{1}__ZplRK8CHStringS1_@8"]
pub unsafe extern "stdcall" fn op_add(a: *const u8, b: *const u8) {}
"""
_EXPORT_NAME_PREFIX_GOOD = """\
extern "C" {
    #[link_name = "\\u{1}__ZplRK8CHStringS1_@8"]
    fn op_add_import(a: *const u8, b: *const u8);
}
pub unsafe extern "stdcall" fn op_add(a: *const u8, b: *const u8) {}
core::arch::global_asm!(
    ".globl \\"__ZplRK8CHStringS1_@8\\"",
    ".set \\"__ZplRK8CHStringS1_@8\\", _op_add@8",
);
"""
_UNSAFE_SURFACE_BAD = """\
pub fn read(p: *const u8) -> u8 {
    unsafe { *p }
}
"""
_UNSAFE_SURFACE_GOOD = """\
pub fn read(p: &u8) -> u8 {
    *p
}
// unsafe { in a comment } and "unsafe fn" in a string are not code
pub const S: &str = "unsafe fn f() {}";
"""
_FOREIGN_ENUM_BAD = """\
#[repr(C)]
pub enum KIND { File = 1, Stream = 2 }
#[no_mangle]
pub unsafe extern "system" fn Close(k: KIND) -> i32 {
    match k { KIND::File => 1, _ => 0 }
}
"""
_FOREIGN_ENUM_GOOD = """\
pub type KIND = i32;
pub const File: KIND = 1;
#[no_mangle]
pub unsafe extern "system" fn Close(k: KIND) -> i32 {
    match k { File => 1, _ => 0 }
}
pub enum Local { A, B }
fn f(l: Local) {}
#[repr(C)]
pub struct Base {
    kind: Local, // foreign-enum: rust-only (a Rust-invented tag)
}
"""
_OR_PATTERN_BITOR_BAD = """\
fn f(u: u32) {
    match u {
        BF_TOP | (BF_RIGHT | BF_LEFT) => {}
        _ => {}
    }
}
"""
_OR_PATTERN_BITOR_GOOD = """\
const RIGHT_LEFT: u32 = BF_RIGHT | BF_LEFT;
fn f(u: u32, x: Option<u32>) {
    match u {
        BF_TOP | RIGHT_LEFT => g(BF_RIGHT | BF_LEFT),
        _ => {}
    }
    match x {
        Some(A | B) => {}
        _ => {}
    }
}
"""
_UNCHECKED_CONST_ASSERT_BAD = """\
fn f(x: u8) {
    const { assert!(core::mem::size_of::<u16>() == 2) };
}
"""
_UNCHECKED_CONST_ASSERT_GOOD = """\
const _: () = assert!(core::mem::size_of::<u16>() == 2);
fn f(x: u8) {
    const _: () = assert!(core::mem::size_of::<u32>() == 4);
}
static S: [core::sync::atomic::AtomicU32; 2] = [const { core::sync::atomic::AtomicU32::new(0) }; 2];
"""
_SWALLOWING_DEBUG_MACRO_GOOD = """\
#[macro_export] macro_rules! DPRINT {
    ($($arg:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($arg)*) };
}
"""
_KFM_MANIFEST = """\
[features]
default = ["kernel", "heaplist"]
kernel = ["rtl-sync/kernel"]
"""
_KFM_BAD = """\
#[cfg(not(feature = "kernel"))]
fn block() {}
"""
_KFM_GOOD = """\
#[cfg(not(feature = "ntoskrnl"))]
fn block() {}
"""
_INERT_CRATE_ALLOW_BAD = """\
#![no_std]
#[allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#[macro_use]
extern crate winedebug_rust;
"""
_INERT_CRATE_ALLOW_GOOD = """\
#![no_std]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#[macro_use]
extern crate winedebug_rust;
"""
_VARIANT_OUTPTR_BAD = """\
// oleacc's Client_EnumVARIANT_Next: the slot's value where C passed its address.
unsafe fn next(rgVar: *mut VARIANT, n: u32) -> i32 {
    AccessibleObjectFromWindow(h, 0, &IID_IDispatch,
        V_DISPATCH!(rgVar.add(n as usize)) as *mut *mut core::ffi::c_void)
}
"""
_VARIANT_OUTPTR_GOOD = """\
unsafe fn next(rgVar: *mut VARIANT, n: u32) -> i32 {
    AccessibleObjectFromWindow(h, 0, &IID_IDispatch,
        core::ptr::addr_of_mut!(V_DISPATCH!(rgVar.add(n as usize))) as *mut *mut core::ffi::c_void)
}
"""
_BYTE_STEP_ONE_BAD = """\
pub unsafe fn folders(h: *mut CFHEADER) -> *mut u8 {
    // C: (PUCHAR)(PCABHeader + 1) -- past the whole header, not one byte.
    (h as *mut u8).add(1)
}
"""

_BYTE_STEP_ONE_GOOD = """\
pub unsafe fn folders(h: *mut CFHEADER) -> *mut u8 {
    h.add(1) as *mut u8
}
pub unsafe fn len_plus_nul(p: *const i8) -> usize {
    strlen(p as *const i8).wrapping_add(1)
}
"""

_PTR_TYPEDEF_CAST_READ_BAD = """\
pub unsafe fn locale(e: PVOID) -> PCWSTR {
    // C: ((PGENENTRY)e)->Id
    (*(e as *mut PGENENTRY).read()).Id
}
"""

_PTR_TYPEDEF_CAST_READ_GOOD = """\
pub unsafe fn locale(e: PVOID) -> PCWSTR {
    (*(e as PGENENTRY)).Id
}
pub unsafe fn slot(h: *mut PVOID) -> PVOID {
    (h as *mut PVOID).read()
}
"""

_INFO_CLASS_BAD = """\
pub unsafe fn extend(fo: PFILE_OBJECT, size: *mut LARGE_INTEGER) -> NTSTATUS {
    // C: FileEndOfFileInformation (20). 2 is FileFullDirectoryInformation.
    IoSetInformation(fo, 2u32, 8, size as PVOID)
}
"""

_INFO_CLASS_GOOD = """\
pub unsafe fn extend(fo: PFILE_OBJECT, size: *mut LARGE_INTEGER) -> NTSTATUS {
    IoSetInformation(fo, _FILE_INFORMATION_CLASS_FileEndOfFileInformation as u32, 8, size as PVOID)
}
extern "system" {
    fn IoSetInformation(fo: PFILE_OBJECT, class: u32, len: u32, buf: PVOID) -> NTSTATUS;
}
"""

_CONST_NARROWING_BAD = """\
pub const SRB_CLASS_FLAGS_PERSISTANT: u32 = 0x20000000;
pub unsafe fn flush(srb: *mut SRB) {
    (*srb).SrbFlags |= (SRB_CLASS_FLAGS_PERSISTANT as USHORT) as u32;
}
"""

# The fix, plus the all-ones idiom that must stay quiet (WEOF, a 0xFF fill byte).
_CONST_NARROWING_GOOD = """\
pub const SRB_CLASS_FLAGS_PERSISTANT: u32 = 0x20000000;
pub const EOF: i32 = -1;
pub const BLOCK_UNUSED: u32 = 0xffffffff;
pub unsafe fn flush(srb: *mut SRB) {
    (*srb).SrbFlags |= SRB_CLASS_FLAGS_PERSISTANT;
    let weof = EOF as u16;
    let fill = BLOCK_UNUSED as u8;
}
"""

_NARROW_WIDE_BAD = """\
pub unsafe fn pattern(FilePattern: UNICODE_STRING) -> bool {
    RtlCompareMemory(FilePattern.Buffer as PVOID, b"*.*\\0".as_ptr() as PVOID, 6) == 6
}
// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//     if (RtlCompareMemory(FilePattern.Buffer, L"*.*", 6) == 6)
"""

# The fix, a macro that builds UTF-16 from a byte literal, and a narrow literal the C also
# passes narrow.
_NARROW_WIDE_GOOD = """\
pub unsafe fn pattern(FilePattern: UNICODE_STRING) -> bool {
    RtlCompareMemory(FilePattern.Buffer as PVOID, STAR_DOT_STAR_W.as_ptr() as PVOID, 6) == 6
        && RtlInitUnicodeString(&mut s, wstr!(b"*.*\\0")) == 0
        && DbgPrint(b"hi\\0".as_ptr()) == 0
}
// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//     if (RtlCompareMemory(FilePattern.Buffer, L"*.*", 6) == 6)
//     RtlInitUnicodeString(&s, L"*.*");
//     DbgPrint("hi");
"""

_CALL_ARG_SWAP_BAD = """\
pub unsafe extern "system" fn InitializeProfiles() -> BOOL {
    let mut szProfilesPath: [WCHAR; 260] = [0; 260];
    let mut szBuffer: [WCHAR; 260] = [0; 260];
    LoadStringW(hInstance, IDS_PROFILEPATH, szProfilesPath.as_mut_ptr(), 260);
    ExpandEnvironmentStringsW(szBuffer.as_mut_ptr(), szProfilesPath.as_mut_ptr(), 260);
    1
}
// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
// BOOL
// InitializeProfiles(VOID)
// {
//     WCHAR szProfilesPath[MAX_PATH];
//     WCHAR szBuffer[MAX_PATH];
//     LoadStringW(hInstance, IDS_PROFILEPATH, szBuffer, ARRAYSIZE(szBuffer));
//     ExpandEnvironmentStringsW(szBuffer, szProfilesPath, ARRAYSIZE(szProfilesPath));
//     return TRUE;
// }
"""

# The fix, plus a Rust alias of the C's variable (`let key = InputBuffer`), which is the same.
_CALL_ARG_SWAP_GOOD = """\
pub unsafe extern "system" fn InitializeProfiles() -> BOOL {
    let mut szProfilesPath: [WCHAR; 260] = [0; 260];
    let mut szBuffer: [WCHAR; 260] = [0; 260];
    LoadStringW(hInstance, IDS_PROFILEPATH, szBuffer.as_mut_ptr(), 260);
    ExpandEnvironmentStringsW(szBuffer.as_mut_ptr(), szProfilesPath.as_mut_ptr(), 260);
    1
}
pub unsafe fn ReadKey(InputBuffer: PVOID) {
    let keyParameters: PVOID = InputBuffer;
    ReadDvd(keyParameters);
}
// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
// BOOL
// InitializeProfiles(VOID)
// {
//     WCHAR szProfilesPath[MAX_PATH];
//     WCHAR szBuffer[MAX_PATH];
//     LoadStringW(hInstance, IDS_PROFILEPATH, szBuffer, ARRAYSIZE(szBuffer));
//     ExpandEnvironmentStringsW(szBuffer, szProfilesPath, ARRAYSIZE(szProfilesPath));
//     return TRUE;
// }
// VOID
// ReadKey(PVOID InputBuffer)
// {
//     PVOID keyParameters;
//     PVOID InputBuffer;
//     ReadDvd(InputBuffer);
// }
"""

_SSE_HELPERS_BAD = """\
#[inline]
pub fn IS_DIRTY_SSE(entry: ULONG_PTR) -> bool {
    (entry & 0x00000008) != 0
}
"""

# mm.h's encoding, including a cfg'd 64-bit mask and a helper built from its siblings.
_SSE_HELPERS_GOOD = """\
#[inline]
fn IS_DIRTY_SSE(sse: ULONG_PTR) -> bool {
    (sse & 0x2) != 0
}
#[inline]
fn PAGE_FROM_SSE(sse: ULONG_PTR) -> ULONG_PTR {
    #[cfg(target_pointer_width = "64")]
    { sse & 0xFFFFFFFFF000 }
    #[cfg(target_pointer_width = "32")]
    { sse & 0xFFFFF000 }
}
#[inline]
fn BUMPREF_SSE(sse: ULONG_PTR) -> ULONG_PTR {
    PAGE_FROM_SSE(sse) | ((SHARE_COUNT_FROM_SSE(sse) + 1) << 3) | (sse & 0x7)
}
"""

_READ_AFTER_CLEAR_BAD = """\
pub unsafe fn delete(PointerPte: PMMPTE, WasDirty: *mut u8) {
    let mut OldPte = MMPTE { Long: 0 };
    OldPte.Long = InterlockedExchangePte(PointerPte, 0);
    if OldPte.Long != 0 {
        *WasDirty = (((*PointerPte).Long >> 6) & 1) as u8;
    }
}
"""

# The fix; and an exchange with a non-zero value, whose location is still meaningful after.
_READ_AFTER_CLEAR_GOOD = """\
pub unsafe fn delete(PointerPte: PMMPTE, WasDirty: *mut u8) {
    let mut OldPte = MMPTE { Long: 0 };
    OldPte.Long = InterlockedExchangePte(PointerPte, 0);
    if OldPte.Long != 0 {
        *WasDirty = ((OldPte.Long >> 6) & 1) as u8;
    }
}
pub unsafe fn protect(PointerPte: PMMPTE, TempPte: MMPTE) -> usize {
    let _ = InterlockedExchangePte(PointerPte, TempPte.Long);
    (*PointerPte).Long
}
"""

_INIT_THEN_MOVE_BAD = """\
pub unsafe fn shutdown() {
    let mut Event: core::mem::MaybeUninit<_> = core::mem::MaybeUninit::uninit();
    KeInitializeEvent(Event.as_mut_ptr(), _EVENT_TYPE_NotificationEvent, 0u8);
    let Event = Event.assume_init();
    send(core::ptr::addr_of!(Event) as *mut _);
}
"""

# The fix; and a MaybeUninit filled by a non-initializer and then read, which is fine.
_INIT_THEN_MOVE_GOOD = """\
pub unsafe fn shutdown() {
    let mut Event: KEVENT = core::mem::zeroed();
    KeInitializeEvent(&mut Event, _EVENT_TYPE_NotificationEvent, 0u8);
    send(&mut Event);
    let mut tmp = core::mem::MaybeUninit::<u32>::uninit();
    REVERSE_BYTES(tmp.as_mut_ptr(), &x);
    let v = tmp.assume_init();
}
"""

_CONTAINING_RECORD_NULL_BAD = """\
pub unsafe fn walk(e: PLIST_ENTRY) -> PDOPE {
    CONTAINING_RECORD(
        e as PVOID,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    ) as PDOPE
}
"""

# The fix; and a declaration, which has the name but no call.
_CONTAINING_RECORD_NULL_GOOD = """\
extern "C" {
    fn CONTAINING_RECORD(address: PVOID, type_size: usize, field_offset: usize) -> PVOID;
}
pub unsafe fn walk(e: PLIST_ENTRY) -> PDOPE {
    CONTAINING_RECORD(
        e as PVOID,
        core::mem::size_of::<DOPE>(),
        core::mem::offset_of!(DOPE, Volume),
    ) as PDOPE
}
"""

_COMMENT_SWALLOWED_BAD = """\
pub unsafe fn load(r: u32) -> i32 {
    match r { 1 => { /* Fail */ // DPRINT removed return STATUS_NOT_REGISTRY_FILE;
    } _ => {} }
    0
}
"""

# The fix, plus prose comments that mention code without being code.
_COMMENT_SWALLOWED_GOOD = """\
pub unsafe fn load(r: u32) -> i32 {
    match r {
        1 => {
            return STATUS_NOT_REGISTRY_FILE; // DPRINT removed: the C printed here
        }
        _ => {}
    }
    // DPRINT removed return X; (a whole-line comment is prose, never code)
    0
}
"""

_CALL_LITERAL_BAD = """\
const CM_CHECK_REGISTRY_PURGE_VOLATILES: u32 = 0x00000002;
pub unsafe fn load() {
    CmpCmdHiveOpen(file, ctx, &mut a, &mut h, 0x00000001u32);
}
// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//     Status = CmpCmdHiveOpen(SourceFile, &Ctx, &Allocate, &CmHive,
//                             CM_CHECK_REGISTRY_PURGE_VOLATILES);
"""

# The value the C names (fine), a literal where the C also passes a literal (fine), and a
# call after `!` in the C that must still count as a call.
_CALL_LITERAL_GOOD = """\
const CM_CHECK_REGISTRY_PURGE_VOLATILES: u32 = 0x00000002;
pub unsafe fn load() {
    CmpCmdHiveOpen(file, ctx, &mut a, &mut h, 2u32);
    SystemParametersInfoW(SPI_GETSCREENSAVETIMEOUT, 0, &mut t, 0);
}
// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//     Status = CmpCmdHiveOpen(SourceFile, &Ctx, &Allocate, &CmHive,
//                             CM_CHECK_REGISTRY_PURGE_VOLATILES);
//     if (!SystemParametersInfoW(SPI_GETSCREENSAVETIMEOUT, 0, &Timeout, 0))
//         SystemParametersInfoW(SPI_SETSCREENSAVETIMEOUT, 600, 0, SPIF_UPDATEINIFILE);
"""

# scan_sizeof_pointer. Seeded from wow64's AFD select marshaller (2026-11-02): C
# `sizeof(*P64)` came back as `size_of_val(&P64)`, the size of the pointer, and select()
# overran the 64-bit heap.
_SIZEOFPTR_BAD = """\
unsafe fn sel(n: usize) -> *mut u8 {
    let mut P64: *mut Hdr64 = core::ptr::null_mut();
    P64 = alloc(core::mem::size_of_val(&P64) + n * 16) as *mut Hdr64;
    P64 as *mut u8
}
"""
_SIZEOFPTR_GOOD = """\
unsafe fn sel(n: usize) -> *mut u8 {
    let mut P64: *mut Hdr64 = core::ptr::null_mut();
    P64 = alloc(core::mem::size_of::<Hdr64>() + n * 16) as *mut Hdr64;
    P64 as *mut u8
}
"""
# scan_extern_copy. Seeded from wow64 (2026-11-02): the C's `extern` BTCpuSetContext became a
# second, never-assigned static in wow64_manual.rs, so NtContinue always failed.
_EXTCOPY_HOME = """\
#[no_mangle]
pub static mut Wow64pBTCpuSetContext: Option<unsafe extern "C" fn()> = None;
"""
_EXTCOPY_BAD = """\
pub static mut Wow64pBTCpuSetContext: Option<unsafe extern "C" fn()> = None;
"""
_EXTCOPY_GOOD = """\
use crate::wow64::Wow64pBTCpuSetContext;
"""

# wall_clock_test_asserts. Seeded from 2026-12-06: host-jobs'
# more_than_128_waiters_work_with_low_file_descriptor_limit and artifact_executor's lease
# test failed at load ~40-55 with a fixed `elapsed() < d`, red-lighting batches that never
# touched them. GOOD: the same wait through test_budget, a LOWER bound (load only helps it),
# and an upper bound outside test code.
_WALLCLOCK_BAD = """
#[test]
fn waiters_finish() {
    let t0 = std::time::Instant::now();
    run_waiters();
    assert!(t0.elapsed() < std::time::Duration::from_secs(5), "too slow");
}
"""
_WALLCLOCK_GOOD = """
pub fn deadline_ok(t0: std::time::Instant) -> bool {
    t0.elapsed() < std::time::Duration::from_secs(5)
}

#[cfg(test)]
mod tests {
    #[test]
    fn waiters_finish() {
        let budget = test_budget::fixed(std::time::Duration::from_secs(5));
        run_waiters();
        budget.check("waiters");
        let t0 = std::time::Instant::now();
        std::thread::sleep(std::time::Duration::from_millis(10));
        assert!(t0.elapsed() >= std::time::Duration::from_millis(10));
    }
}
"""

CONTROLS: list[Control] = [
    Control(
        # combase WindowsTrimStringEnd never rejected an empty string (2026-12-19).
        name="scan_guard_compares_own_error",
        script="tools/vibeos-lint/src/rules/guard_compares_own_error.rs",
        bad={
            "sdk/lib/rust/w-rust/src/string.rs": "pub fn trim(len: u32) -> i32 {\n"
            "    if len == E_INVALIDARG as u32 {\n        return E_INVALIDARG;\n    }\n"
            "    S_OK\n}\n"
        },
        good={
            "sdk/lib/rust/w-rust/src/string.rs": "pub fn trim(len: u32, hr: i32) -> i32 {\n"
            "    if len == 0 {\n        return E_INVALIDARG;\n    }\n"
            "    if hr == E_NOINTERFACE {\n        return E_NOINTERFACE;\n    }\n    S_OK\n}\n"
        },
    ),
    Control(
        # rshell's POST_BUILD copy on its cargo target ran every build (2026-12-06).
        name="build_event_on_custom_target",
        script="tools/vibeos-lint/src/rules/build_event_on_custom_target.rs",
        bad={
            "base/shell/rshell/CMakeLists.txt": "add_cargo_module(rshell rshell-cargo rshell.dll\n"
            "    KIND win32dll)\nadd_custom_command(TARGET rshell POST_BUILD\n"
            '  COMMAND "${CMAKE_COMMAND}" -E copy rshell.dll ../explorer/rshell.dll)\n'
        },
        good={
            "base/shell/rshell/CMakeLists.txt": "add_cargo_module(rshell rshell-cargo rshell.dll\n"
            "    KIND win32dll)\nadd_custom_command(OUTPUT ../explorer/rshell.dll\n"
            '  COMMAND "${CMAKE_COMMAND}" -E copy rshell.dll ../explorer/rshell.dll\n'
            "  DEPENDS rshell.dll rshell)\nadd_library(legide MODULE a.c)\n"
            "add_custom_command(TARGET legide POST_BUILD COMMAND p)\n"
        },
    ),
    Control(
        # Libraries built by Rust 1.92 stayed in trees that had moved to 1.100 (2026-12-27).
        name="cargo_rule_toolchain_dep",
        script="tools/vibeos-lint/src/rules/cargo_rule_toolchain_dep.rs",
        bad={
            "sdk/lib/x/CMakeLists.txt": "add_custom_command(OUTPUT ${X_LIB}\n"
            "    COMMAND cargo build -p x-rust\n    DEPENDS ${X_SRCS})\n"
        },
        good={
            "sdk/lib/x/CMakeLists.txt": "add_custom_command(OUTPUT ${X_LIB}\n"
            "    COMMAND cargo build -p x-rust\n    DEPENDS ${RUST_TOOLCHAIN_INPUTS} ${X_SRCS})\n"
        },
    ),
    Control(
        # windowscodecs' DllGetClassObject bound to ole32's import thunk (2026-12-05).
        name="cell_body_before_imports",
        script="tools/vibeos-lint/src/rules/cell_body_before_imports.rs",
        bad={
            "sdk/lib/rust/m-cargo/build.rs": '    "x86_64" => &["engine:wine", "import:ole32", '
            '"body", "import:kernel32"],\n'
        },
        good={
            "sdk/lib/rust/m-cargo/build.rs": '    "x86_64" => &["engine:wine", "body", '
            '"import:ole32", "import:kernel32"],\n'
        },
    ),
    Control(
        name="wall_clock_test_asserts",
        script="tools/vibeos-lint/src/rules/wall_clock_test_asserts.rs",
        bad={"tools/host-jobs/tests/processes.rs": _WALLCLOCK_BAD},
        good={"tools/host-jobs/src/lease.rs": _WALLCLOCK_GOOD},
        pass_files=True,
    ),
    Control(
        name="scan_sizeof_pointer",
        script="tools/scan_sizeof_pointer.py",
        argv=["--lint"],
        bad={"sdk/lib/rust/w-rust/src/afd.rs": _SIZEOFPTR_BAD},
        good={"sdk/lib/rust/w-rust/src/afd.rs": _SIZEOFPTR_GOOD},
    ),
    Control(
        name="scan_extern_copy",
        script="tools/scan_extern_copy.py",
        argv=["--lint"],
        bad={
            "sdk/lib/rust/w-rust/src/wow64.rs": _EXTCOPY_HOME,
            "sdk/lib/rust/w-rust/src/manual.rs": _EXTCOPY_BAD,
        },
        good={
            "sdk/lib/rust/w-rust/src/wow64.rs": _EXTCOPY_HOME,
            "sdk/lib/rust/w-rust/src/manual.rs": _EXTCOPY_GOOD,
        },
    ),
    Control(
        name="scan_byteptr_stride",
        script="tools/scan_byteptr_stride.py",
        argv=["--lint"],
        bad={"recinfo.rs": _BYTEPTR_BAD},
        good={"recinfo.rs": _BYTEPTR_GOOD},
    ),
    Control(
        name="scan_gmem_flags",
        script="tools/scan_gmem_flags.py",
        argv=["--lint"],
        bad={"olepicture.rs": _GMEM_BAD},
        good={"olepicture.rs": _GMEM_GOOD},
    ),
    Control(
        name="scan_raw_bitfield",
        script="tools/scan_raw_bitfield.py",
        argv=["--lint"],
        bad={"satl.rs": _RAWBF_BAD},
        good={"satl.rs": _RAWBF_GOOD},
    ),
    Control(
        name="scan_let_shadow",
        script="tools/scan_let_shadow.py",
        argv=["--lint"],
        bad={"hwdisk.rs": _SHADOW_BAD},
        good={"hwdisk.rs": _SHADOW_GOOD},
    ),
    Control(
        name="scan_winerror_consts",
        script="tools/scan_winerror_consts.py",
        argv=["--lint"],
        bad={"olesys.rs": _WINERR_BAD},
        good={"olesys.rs": _WINERR_GOOD},
    ),
    Control(
        name="scan_case_bitor_pattern",
        script="tools/scan_case_bitor_pattern.py",
        argv=["--lint"],
        bad={"treeview.c": _CASE_BITOR_C, "treeview.rs": _CASE_BITOR_BAD},
        good={"treeview.c": _CASE_BITOR_C, "treeview.rs": _CASE_BITOR_GOOD},
    ),
    # The parenthesized form needs no C beside it (uxtheme's draw_diag_edge).
    Control(
        name="scan_case_bitor_pattern",
        script="tools/scan_case_bitor_pattern.py",
        argv=["--lint"],
        bad={"draw.rs": _OR_PATTERN_BITOR_BAD},
        good={"draw.rs": _OR_PATTERN_BITOR_GOOD},
    ),
    Control(
        name="scan_list_walk_from_head",
        script="tools/scan_list_walk_from_head.py",
        argv=["--lint"],
        bad={"irotp.rs": _LISTWALK_BAD},
        good={"irotp.rs": _LISTWALK_GOOD},
    ),
    Control(
        name="scan_list_walk_cursor_after_loop",
        script="tools/scan_list_walk_cursor_after_loop.py",
        argv=["--lint", "--root"],
        bad={"threadpool.rs": _LISTCURSOR_BAD},
        good={"threadpool.rs": _LISTCURSOR_GOOD},
    ),
    Control(
        name="scan_dowhile_continue",
        script="tools/scan_dowhile_continue.py",
        argv=["--lint"],
        bad={"install.rs": _DOWHILE_BAD},
        good={"install.rs": _DOWHILE_GOOD},
    ),
    Control(
        name="scan_dropped_asserts",
        script="tools/scan_dropped_asserts.py",
        argv=["--root"],
        bad={"miarm.h": _DROPPED_ASSERT_H, "bridge.rs": _DROPPED_ASSERT_BAD},
        good={"miarm.h": _DROPPED_ASSERT_H, "bridge.rs": _DROPPED_ASSERT_GOOD},
    ),
    Control(
        name="scan_assert_polarity",
        script="tools/scan_assert_polarity.py",
        argv=["--root"],
        bad={"src/init.rs": _ASSERT_POLARITY_BAD},
        good={"src/init.rs": _ASSERT_POLARITY_GOOD},
    ),
    Control(
        name="scan_rawdylib_linkname",
        script="tools/scan_rawdylib_linkname.py",
        argv=["--root"],
        bad={"src/glue.rs": _RAWDYLIB_BAD},
        good={"src/glue.rs": _RAWDYLIB_GOOD},
    ),
    Control(
        name="vendored_registry",
        script="tools/vendored.py",
        argv=["--repo"],
        bad={
            "vendor.yaml": _VENDOR_BAD_YAML,
            "libs/known/VENDORED": _VENDOR_STAMP,
            "libs/known/a.c": "int a;\n",
            "libs/surprise/b.c": "int b;\n",
        },
        good={
            "vendor.yaml": _VENDOR_GOOD_YAML,
            "libs/known/VENDORED": _VENDOR_STAMP,
            "libs/known/a.c": "int a;\n",
            "libs/surprise/VENDORED": _VENDOR_STAMP_2,
            "libs/surprise/b.c": "int b;\n",
        },
    ),
    Control(
        name="scan_dropped_prints",
        script="tools/scan_dropped_prints.py",
        argv=["--lint"],
        bad={"cmsysini.rs": _DROPPEDPRINT_BAD},
        good={"cmsysini.rs": _DROPPEDPRINT_GOOD},
        pass_files=True,
    ),
    Control(
        name="scan_dropped_seh_pairs",
        script="tools/scan_dropped_seh_pairs.py",
        argv=["--lint"],
        bad={
            "ntos.cmake": _SEHPAIR_CMAKE,
            "ntoskrnl/lpc/reply.c": _SEHPAIR_C,
            "sdk/lib/rust/lpc-rust/src/reply.rs": _SEHPAIR_BAD_RS,
        },
        good={
            "ntos.cmake": _SEHPAIR_CMAKE,
            "ntoskrnl/lpc/reply.c": _SEHPAIR_C,
            "sdk/lib/rust/lpc-rust/src/reply.rs": _SEHPAIR_GOOD_RS,
        },
    ),
    Control(
        name="scan_raising_probes",
        script="tools/scan_raising_probes.py",
        argv=["--lint"],
        bad={"sdk/lib/rust/ex-rust/src/uuid.rs": _RAISINGPROBE_BAD},
        good={"sdk/lib/rust/ex-rust/src/uuid.rs": _RAISINGPROBE_GOOD},
    ),
    Control(
        name="scan_raising_probes",
        script="tools/scan_raising_probes.py",
        argv=["--lint"],
        bad={"sdk/lib/rust/win32k-rust/src/mem.rs": _RAISINGMDL_BAD},
        good={"sdk/lib/rust/win32k-rust/src/mem.rs": _RAISINGMDL_GOOD},
    ),
    Control(
        name="scan_raw_user_access",
        script="tools/scan_raw_user_access.py",
        argv=[],
        bad={"sdk/lib/rust/ex-rust/src/keyedevt.rs": _RAWUSER_BAD},
        good={"sdk/lib/rust/ex-rust/src/keyedevt.rs": _RAWUSER_GOOD},
    ),
    Control(
        name="scan_double_fetch",
        script="tools/scan_double_fetch.py",
        argv=["--lint"],
        bad={"sdk/lib/rust/ex-rust/src/dblfetch.rs": _DBLFETCH_BAD},
        good={"sdk/lib/rust/ex-rust/src/dblfetch.rs": _DBLFETCH_GOOD},
    ),
    Control(
        name="scan_safe_probe_deref",
        script="tools/scan_safe_probe_deref.py",
        argv=["--lint"],
        bad={"sdk/lib/rust/ks-rust/src/property.rs": _SAFEPROBE_BAD},
        good={"sdk/lib/rust/ks-rust/src/property.rs": _SAFEPROBE_GOOD},
    ),
    Control(
        name="strip_msvc_cmake",
        script="tools/strip_msvc_cmake.py",
        argv=["--check"],
        bad={"CMakeLists.txt": "if(MSVC OR X)\n    a()\nendif()\n"},
        good={"CMakeLists.txt": 'if(CMAKE_C_COMPILER_ID STREQUAL "Clang")\n    a()\nendif()\n'},
        pass_files=True,
        file_suffix="CMakeLists.txt",
    ),
    Control(
        name="scan_dropped_probes",
        script="tools/scan_dropped_probes.py",
        argv=["--lint"],
        bad={"ntapi.rs": _DROPPEDPROBE_BAD},
        good={"ntapi.rs": _DROPPEDPROBE_GOOD},
        pass_files=True,
    ),
    Control(
        name="scan_unpruned_walk",
        script="tools/scan_unpruned_walk.py",
        argv=["--lint"],
        bad={"walker.py": _UNPRUNED_BAD},
        good={"walker.py": _UNPRUNED_GOOD},
    ),
    Control(
        name="scan_macro_fn_shadow",
        script="tools/scan_macro_fn_shadow.py",
        argv=["--lint"],
        bad={"recycle_bin.rs": _MACROSHADOW_BAD},
        good={"recycle_bin.rs": _MACROSHADOW_GOOD},
        pass_files=True,
    ),
    Control(
        name="scan_macro_fn_shadow",
        script="tools/scan_macro_fn_shadow.py",
        argv=["--lint"],
        bad={"close.rs": _MACROSHADOW_DDK_BAD},
        good={"close.rs": _MACROSHADOW_DDK_GOOD},
        pass_files=True,
    ),
    Control(
        name="scan_mask_drift",
        script="tools/scan_mask_drift.py",
        argv=["--lint"],
        bad={"ntapi.rs": _MASKDRIFT_BAD},
        good={"ntapi.rs": _MASKDRIFT_GOOD},
        pass_files=True,
    ),
    Control(
        name="scan_type_alias_contradictions",
        script="tools/scan_type_alias_contradictions.py",
        argv=["--lint"],
        bad={"types_i386.rs": _ALIAS_BAD_A, "dirsup.rs": _ALIAS_BAD_B},
        good={"types_i386.rs": _ALIAS_GOOD_A, "dirsup.rs": _ALIAS_GOOD_B},
    ),
    Control(
        name="scan_varargs_shim_parity",
        script="tools/scan_varargs_shim_parity.py",
        argv=["--lint"],
        bad={"wcs.c": _SHIM_WCS, "rust_varargs_shim.c": _SHIM_BAD, "stdio.h": _SHIM_STDIO},
        good={"wcs.c": _SHIM_WCS, "rust_varargs_shim.c": _SHIM_GOOD, "stdio.h": _SHIM_STDIO},
    ),
    Control(
        name="scan_doc_sections",
        script="tools/scan_doc_sections.py",
        argv=["--lint"],
        bad={"bad.md": _DOC_SECTIONS_BAD},
        good={"good.md": _DOC_SECTIONS_GOOD},
        pass_files=True,
        file_suffix=".md",
    ),
    Control(
        name="scan_extern_arity",
        script="tools/scan_extern_arity.py",
        bad={
            "Cargo.toml": _ARITY_CARGO,
            "src/lib.rs": _ARITY_BAD_LIB,
            "src/shim.rs": _ARITY_BAD_SHIM,
            "src/caller.rs": _ARITY_BAD_CALLER,
        },
        good={
            "Cargo.toml": _ARITY_CARGO,
            "src/lib.rs": _ARITY_GOOD_LIB,
            "src/shim.rs": _ARITY_GOOD_SHIM,
            "src/caller.rs": _ARITY_GOOD_CALLER,
        },
    ),
    Control(
        name="scan_orphan_modules",
        script="tools/scan_orphan_modules.py",
        bad={
            "Cargo.toml": _ORPHAN_CARGO,
            "src/lib.rs": _ORPHAN_BAD_LIB,
            "src/live.rs": _ORPHAN_BAD_LIVE,
            "src/orphan.rs": _ORPHAN_BAD_ORPHAN,
        },
        good={
            "Cargo.toml": _ORPHAN_CARGO,
            "src/lib.rs": _ORPHAN_GOOD_LIB,
            "src/live.rs": _ORPHAN_BAD_LIVE,
            "src/async.rs": _ORPHAN_GOOD_ASYNC,
            "src/orphan.rs": _ORPHAN_GOOD_ORPHAN,
        },
    ),
    Control(
        name="scan_bugcheck_codes",
        script="tools/scan_bugcheck_codes.py",
        argv=["--lint"],
        bad={"bad.rs": _BUGCHECK_BAD},
        good={"good.rs": _BUGCHECK_GOOD},
    ),
    Control(
        name="scan_assert_to_ub",
        script="tools/scan_assert_to_ub.py",
        argv=["--lint"],
        bad={"bad.rs": _ASSERT_UB_BAD},
        good={"good.rs": _ASSERT_UB_GOOD},
    ),
    Control(
        name="scan_ptr_byte_diff",
        script="tools/scan_ptr_byte_diff.py",
        argv=["--lint"],
        bad={"version-rust/src/lib.rs": _PTR_BYTE_DIFF_BAD},
        good={"version-rust/src/lib.rs": _PTR_BYTE_DIFF_GOOD},
    ),
    Control(
        name="scan_misaligned_cast",
        script="tools/scan_misaligned_cast.py",
        argv=["--lint"],
        bad={"sha1.rs": _MISALIGNED_CAST_BAD},
        good={"sha1.rs": _MISALIGNED_CAST_GOOD},
    ),
    Control(
        name="scan_dropped_null_guard",
        script="tools/scan_dropped_null_guard.py",
        argv=["--lint"],
        bad={"compress/src/lib.rs": _NULL_GUARD_BAD},
        good={"compress/src/lib.rs": _NULL_GUARD_GOOD},
    ),
    Control(
        name="scan_constant_placement",
        script="tools/scan_constant_placement.py",
        argv=["--lint"],
        bad={"usbuhci/src/usbuhci.rs": _PLACEMENT_BAD},
        good={"usbuhci/src/usbuhci.rs": _PLACEMENT_GOOD},
    ),
    Control(
        name="scan_store_on_failure",
        script="tools/scan_store_on_failure.py",
        argv=["--lint"],
        bad={"rust/compress/src/lib.rs": _STORE_ON_FAILURE_BAD},
        good={"rust/compress/src/lib.rs": _STORE_ON_FAILURE_GOOD},
    ),
    Control(
        name="scan_bool_width",
        script="tools/scan_bool_width.py",
        argv=["--lint"],
        bad=_BOOL_WIDTH_BAD,
        good=_BOOL_WIDTH_GOOD,
    ),
    Control(
        name="scan_duplicate_symbols",
        script="tools/scan_duplicate_symbols.py",
        argv=["--lint"],
        bad=_DUP_BAD,
        good=_DUP_GOOD,
    ),
    Control(
        name="scan_export_shadows",
        script="tools/scan_export_shadows.py",
        argv=["--lint"],
        bad=_EXPORT_SHADOW_BAD,
        good=_EXPORT_SHADOW_GOOD,
    ),
    Control(
        name="null_offset_to_offset_of",
        script="tools/null_offset_to_offset_of.py",
        argv=["--lint"],
        bad={"rust/eventlog-rust/src/file.rs": _NULL_PLACE_BAD},
        good={"rust/eventlog-rust/src/file.rs": _NULL_PLACE_GOOD},
    ),
    Control(
        name="scan_fnclass_cc",
        script="tools/scan_fnclass_cc.py",
        argv=["--lint"],
        bad={"rust/cdrom-rust/src/common.rs": _FNCLASS_BAD},
        good={"rust/cdrom-rust/src/common.rs": _FNCLASS_GOOD},
    ),
    Control(
        name="scan_version_vs_c",
        script="tools/scan_version_vs_c.py",
        argv=["--lint"],
        bad={"rust/fastfat-rust/src/lockctrl.rs": _VERSION_BAD},
        good={"rust/fastfat-rust/src/lockctrl.rs": _VERSION_GOOD},
    ),
    Control(
        name="scan_cfg_vs_c",
        script="tools/scan_cfg_vs_c.py",
        argv=["--lint"],
        bad={
            "rust/ntoskrnl-rust/src/ke/bug.rs": _SMP_CFG_BAD,
            "rust/user32-rust/src/windows/class.rs": _WIN64_CFG_BAD,
            "rust/rtlk-rust/src/misc.rs": _DEAD_CFG_BAD,
        },
        good={
            "rust/ntoskrnl-rust/src/ke/bug.rs": _SMP_CFG_GOOD,
            "rust/user32-rust/src/windows/class.rs": _WIN64_CFG_GOOD,
            "rust/rtlk-rust/src/misc.rs": _DEAD_CFG_GOOD,
        },
    ),
    Control(
        name="scan_atl_slot_cast",
        script="tools/scan_atl_slot_cast.py",
        bad={"mmc.rs": _ATL_SLOT_CAST_BAD},
        good={"mmc.rs": _ATL_SLOT_CAST_GOOD},
    ),
    Control(
        name="scan_bitwise_not_bool",
        script="tools/scan_bitwise_not_bool.py",
        argv=["--lint"],
        bad={"bad.rs": _BITWISE_NOT_BAD},
        good={"good.rs": _BITWISE_NOT_GOOD},
    ),
    # Its second half goes by the operand's type: no comparison needed, and a bool is fine.
    Control(
        name="scan_bitwise_not_bool",
        script="tools/scan_bitwise_not_bool.py",
        argv=["--lint"],
        bad={"cast.rs": "pub fn apply(flags: u32) -> BOOL {\n    !(flags & 0x80) as BOOL\n}\n"},
        good={"cast.rs": "pub fn apply(ready: bool) -> BOOL {\n    (!ready) as BOOL\n}\n"},
    ),
    Control(
        name="scan_abandoned_translation",
        script="tools/scan_abandoned_translation.py",
        argv=["--lint"],
        bad={"bad.rs": _ABANDONED_BAD},
        good={"good.rs": _ABANDONED_GOOD},
    ),
    Control(
        name="scan_flag_word_raw_hex",
        script="tools/scan_flag_word_raw_hex.py",
        argv=["--lint"],
        bad={"bad.rs": _FLAG_WORD_HEX_BAD},
        good={"good.rs": _FLAG_WORD_HEX_GOOD},
    ),
    Control(
        name="scan_hkey_zero_extend",
        script="tools/scan_hkey_zero_extend.py",
        argv=["--lint"],
        bad={"bad.rs": _HKEY_ZERO_EXTEND_BAD},
        good={"good.rs": _HKEY_ZERO_EXTEND_GOOD},
    ),
    Control(
        name="scan_override_self_dispatch",
        script="tools/scan_override_self_dispatch.py",
        argv=["--lint"],
        bad={"bad.rs": _OVERRIDE_SELF_DISPATCH_BAD},
        good={"good.rs": _OVERRIDE_SELF_DISPATCH_GOOD},
    ),
    Control(
        name="scan_info_class_literals",
        script="tools/scan_info_class_literals.py",
        argv=["--lint"],
        bad={"bad.rs": _INFO_CLASS_BAD},
        good={"good.rs": _INFO_CLASS_GOOD},
    ),
    Control(
        name="scan_const_narrowing_cast",
        script="tools/scan_const_narrowing_cast.py",
        argv=["--lint"],
        bad={"bad.rs": _CONST_NARROWING_BAD},
        good={"good.rs": _CONST_NARROWING_GOOD},
    ),
    Control(
        name="scan_narrow_vs_wide_literal",
        script="tools/scan_narrow_vs_wide_literal.py",
        argv=["--lint"],
        bad={"bad.rs": _NARROW_WIDE_BAD},
        good={"good.rs": _NARROW_WIDE_GOOD},
    ),
    Control(
        name="scan_call_arg_swap",
        script="tools/scan_call_arg_swap.py",
        argv=["--lint"],
        bad={"bad.rs": _CALL_ARG_SWAP_BAD},
        good={"good.rs": _CALL_ARG_SWAP_GOOD},
    ),
    Control(
        name="scan_sse_helpers",
        script="tools/scan_sse_helpers.py",
        argv=["--lint"],
        bad={"bad.rs": _SSE_HELPERS_BAD},
        good={"good.rs": _SSE_HELPERS_GOOD},
    ),
    Control(
        name="scan_read_after_clear",
        script="tools/scan_read_after_clear.py",
        argv=["--lint"],
        bad={"bad.rs": _READ_AFTER_CLEAR_BAD},
        good={"good.rs": _READ_AFTER_CLEAR_GOOD},
    ),
    Control(
        name="scan_init_then_move",
        script="tools/scan_init_then_move.py",
        argv=["--lint"],
        bad={"bad.rs": _INIT_THEN_MOVE_BAD},
        good={"good.rs": _INIT_THEN_MOVE_GOOD},
    ),
    Control(
        name="scan_containing_record_null",
        script="tools/scan_containing_record_null.py",
        argv=["--lint"],
        bad={"bad.rs": _CONTAINING_RECORD_NULL_BAD},
        good={"good.rs": _CONTAINING_RECORD_NULL_GOOD},
    ),
    Control(
        name="scan_comment_swallowed_code",
        script="tools/scan_comment_swallowed_code.py",
        argv=["--lint"],
        bad={"bad.rs": _COMMENT_SWALLOWED_BAD},
        good={"good.rs": _COMMENT_SWALLOWED_GOOD},
    ),
    Control(
        name="scan_call_literal_vs_c",
        script="tools/scan_call_literal_vs_c.py",
        argv=["--lint"],
        bad={"bad.rs": _CALL_LITERAL_BAD},
        good={"good.rs": _CALL_LITERAL_GOOD},
    ),
    Control(
        name="scan_formatless_printf",
        script="tools/scan_formatless_printf.py",
        argv=["--lint"],
        bad={"bad.rs": _FORMATLESS_PRINTF_BAD},
        good={"good.rs": _FORMATLESS_PRINTF_GOOD},
    ),
    Control(
        name="scan_byte_step_one",
        script="tools/scan_byte_step_one.py",
        argv=["--lint"],
        bad={"bad.rs": _BYTE_STEP_ONE_BAD},
        good={"good.rs": _BYTE_STEP_ONE_GOOD},
    ),
    Control(
        name="scan_silent_unimplemented",
        script="tools/scan_silent_unimplemented.py",
        argv=["--lint"],
        bad={"bad.rs": _SILENT_UNIMPLEMENTED_BAD},
        good={"good.rs": _SILENT_UNIMPLEMENTED_GOOD},
    ),
    Control(
        name="scan_unchecked_const_assert",
        script="tools/scan_unchecked_const_assert.py",
        argv=["--lint"],
        bad={"bad.rs": _UNCHECKED_CONST_ASSERT_BAD},
        good={"good.rs": _UNCHECKED_CONST_ASSERT_GOOD},
    ),
    Control(
        name="scan_export_name_prefix",
        script="tools/scan_export_name_prefix.py",
        argv=["--lint"],
        bad={"cpp_exports.rs": _EXPORT_NAME_PREFIX_BAD},
        good={"cpp_exports.rs": _EXPORT_NAME_PREFIX_GOOD},
    ),
    Control(
        name="scan_string_length",
        script="tools/vibeos-lint/src/rules/string_length.rs",
        bad={"sdk/lib/rust/x-rust/src/a.rs": _STRING_LENGTH_BAD},
        good={"sdk/lib/rust/x-rust/src/a.rs": _STRING_LENGTH_GOOD},
    ),
    Control(
        name="scan_unsafe_surface",
        script="tools/scan_unsafe_surface.py",
        argv=["--lint"],
        # A crate with no row is admitted at its first count, so growth needs a row.
        bad={
            "sdk/lib/rust/w-rust/src/lib.rs": _UNSAFE_SURFACE_BAD,
            "tools/lint-baseline/unsafe_surface_counts.txt": "w-rust 0\n",
        },
        good={
            "sdk/lib/rust/w-rust/src/lib.rs": _UNSAFE_SURFACE_GOOD,
            "tools/lint-baseline/unsafe_surface_counts.txt": "w-rust 0\n",
        },
    ),
    # A flipped TU whose C is gone from the repo (and no oracle root holds it) must be loud:
    # the C-comparison rules would otherwise pass with nothing to check.
    Control(
        name="scan_missing_c_twin",
        script="tools/vibeos-lint/src/rules/missing_c_twin.rs",
        bad={
            "tools/cohab-registry.json": '{"dll/w/gone.c": {"rust_crate": "w-rust"}}\n',
            "sdk/lib/rust/w-rust/src/lib.rs": "",
        },
        good={
            "tools/cohab-registry.json": '{"dll/w/kept.c": {"rust_crate": "w-rust"}}\n',
            "dll/w/kept.c": "int f(void) { return 0; }\n",
            "sdk/lib/rust/w-rust/src/lib.rs": "",
        },
    ),
    # The other direction: a row above the actual count is headroom a regression spends unseen
    # (sxs-rust was recorded at 64 with 61 real, batch 442).
    Control(
        name="scan_unsafe_surface",
        script="tools/scan_unsafe_surface.py",
        argv=["--lint"],
        bad={
            "sdk/lib/rust/w-rust/src/lib.rs": _UNSAFE_SURFACE_BAD,
            "tools/lint-baseline/unsafe_surface_counts.txt": "w-rust 3\n",
        },
        good={
            "sdk/lib/rust/w-rust/src/lib.rs": _UNSAFE_SURFACE_BAD,
            "tools/lint-baseline/unsafe_surface_counts.txt": "w-rust 1\n",
        },
    ),
    Control(
        name="scan_foreign_enum",
        script="tools/scan_foreign_enum.py",
        argv=["--lint"],
        bad={"find.rs": _FOREIGN_ENUM_BAD},
        good={"find.rs": _FOREIGN_ENUM_GOOD},
    ),
    Control(
        name="scan_swallowing_debug_macro",
        script="tools/scan_swallowing_debug_macro.py",
        argv=["--lint"],
        bad={"bad.rs": _SWALLOWING_DEBUG_MACRO_BAD},
        good={"good.rs": _SWALLOWING_DEBUG_MACRO_GOOD},
    ),
    Control(
        name="scan_kernel_feature_mode",
        script="tools/scan_kernel_feature_mode.py",
        argv=["--lint"],
        bad={
            "sdk/lib/rust/rtl-rust/Cargo.toml": _KFM_MANIFEST,
            "sdk/lib/rust/rtl-sync/src/srw.rs": _KFM_BAD,
        },
        good={
            "sdk/lib/rust/rtl-rust/Cargo.toml": _KFM_MANIFEST,
            "sdk/lib/rust/rtl-sync/src/srw.rs": _KFM_GOOD,
        },
    ),
    Control(
        name="scan_inert_crate_allow",
        script="tools/scan_inert_crate_allow.py",
        argv=["--lint"],
        bad={"lib.rs": _INERT_CRATE_ALLOW_BAD},
        good={"lib.rs": _INERT_CRATE_ALLOW_GOOD},
    ),
    Control(
        name="scan_variant_outptr",
        script="tools/scan_variant_outptr.py",
        argv=["--lint"],
        bad={"bad.rs": _VARIANT_OUTPTR_BAD},
        good={"good.rs": _VARIANT_OUTPTR_GOOD},
    ),
    Control(
        name="scan_ptr_typedef_cast_read",
        script="tools/scan_ptr_typedef_cast_read.py",
        argv=["--lint"],
        bad={"bad.rs": _PTR_TYPEDEF_CAST_READ_BAD},
        good={"good.rs": _PTR_TYPEDEF_CAST_READ_GOOD},
    ),
    Control(
        name="scan_variadic_array_arg",
        script="tools/scan_variadic_array_arg.py",
        argv=["--lint"],
        bad={"bad.rs": _VARIADIC_ARRAY_BAD},
        good={"good.rs": _VARIADIC_ARRAY_GOOD},
    ),
    Control(
        name="scan_variadic_array_arg",
        script="tools/scan_variadic_array_arg.py",
        argv=["--lint"],
        bad={"bad.rs": _VARIADIC_ARRAY_BARE_BAD},
        good={"good.rs": _VARIADIC_ARRAY_BARE_GOOD},
    ),
    Control(
        name="scan_magic_offsets",
        script="tools/scan_magic_offsets.py",
        argv=["--lint"],
        bad={"bad.rs": _MAGIC_OFFSET_BAD},
        good={"good.rs": _MAGIC_OFFSET_GOOD},
    ),
    Control(
        name="lint_kernel",
        script="tools/lint_kernel.py",
        bad={"bad.rs": _LINT_KERNEL_BAD},
        good={"good.rs": _LINT_KERNEL_GOOD},
        # Takes explicit files; handed a directory it silently scans nothing and
        # prints "No unprotected output pointer writes found." — a clean bill of
        # health for a tree it never looked at.
        pass_files=True,
    ),
    Control(
        name="scan_silent_failures",
        script="tools/scan_silent_failures.py",
        # --no-cache is REQUIRED, not tidiness: this scanner memoises results by
        # file hash, so without it a control could "pass" off a cache entry while
        # the matcher never ran — precisely the kind of false green this file
        # exists to prevent.
        argv=["--lint", "--no-cache"],
        bad={"bad.rs": _SILENT_FAIL_BAD},
        good={"good.rs": _SILENT_FAIL_GOOD},
        pass_files=True,
    ),
    Control(
        name="scan_dangling_transmute",
        script="tools/scan_dangling_transmute.py",
        argv=["--lint"],
        bad={"bad.rs": _DANGLING_BAD},
        good={"good.rs": _DANGLING_GOOD},
    ),
    Control(
        name="scan_opaque_ptr_arith",
        script="tools/scan_opaque_ptr_arith.py",
        argv=["--lint"],
        bad={"x-sys/src/opaque_fixture_bindgen.rs": _OPAQUE_BINDGEN, "src/bad.rs": _OPAQUE_BAD},
        good={"x-sys/src/opaque_fixture_bindgen.rs": _OPAQUE_BINDGEN, "src/good.rs": _OPAQUE_GOOD},
    ),
    Control(
        name="scan_fnptr_abi_transmute",
        script="tools/scan_fnptr_abi_transmute.py",
        argv=["--lint"],
        bad={"bad.rs": _FNABI_BAD, "bad_typed.rs": _FNABI_BAD_TYPED},
        good={"good.rs": _FNABI_GOOD},
    ),
    Control(
        name="scan_marker_width",
        script="tools/vibeos-lint/src/rules/marker_width.rs",
        bad={"sdk/lib/rust/x-rust/src/analyzer.rs": _MARKER_BAD},
        good={"sdk/lib/rust/x-rust/src/analyzer.rs": _MARKER_GOOD},
    ),
    Control(
        name="scan_procaddr_cconv",
        script="tools/vibeos-lint/src/rules/procaddr_cconv.rs",
        bad={"sdk/lib/rust/x-rust/src/init.rs": _PROCADDR_BAD},
        good={"sdk/lib/rust/x-rust/src/init.rs": _PROCADDR_GOOD},
    ),
    Control(
        name="scan_undeclared_cfg",
        script="tools/vibeos-lint/src/rules/undeclared_cfg.rs",
        bad={
            "sdk/lib/rust/x-rust/Cargo.toml": _UNDECLARED_CFG_MANIFEST,
            "sdk/lib/rust/x-rust/src/lib.rs": _UNDECLARED_CFG_BAD,
        },
        good={
            "sdk/lib/rust/x-rust/Cargo.toml": _UNDECLARED_CFG_MANIFEST,
            "sdk/lib/rust/x-rust/build.rs": _UNDECLARED_CFG_BUILD_RS,
            "sdk/lib/rust/x-rust/src/lib.rs": _UNDECLARED_CFG_GOOD,
        },
    ),
    Control(
        name="scan_com_vtbl_c_abi",
        script="tools/vibeos-lint/src/rules/com_vtbl_c_abi.rs",
        bad={"sdk/lib/rust/x-rust/src/uri.rs": _COM_VTBL_BAD},
        good={"sdk/lib/rust/x-rust/src/uri.rs": _COM_VTBL_GOOD},
    ),
    Control(
        name="scan_duplicate_conditions",
        script="tools/vibeos-lint/src/rules/duplicate_conditions.rs",
        bad={"sdk/lib/rust/x-rust/src/lib.rs": _DUPCOND_BAD},
        good={"sdk/lib/rust/x-rust/src/lib.rs": _DUPCOND_GOOD},
    ),
    Control(
        name="scan_copy_arg_order",
        script="tools/vibeos-lint/src/rules/copy_arg_order.rs",
        bad={"sdk/lib/rust/x-rust/src/lib.rs": _COPY_ORDER_BAD},
        good={"sdk/lib/rust/x-rust/src/lib.rs": _COPY_ORDER_GOOD},
    ),
    Control(
        name="scan_place_over_nullable",
        script="tools/vibeos-lint/src/rules/place_over_nullable.rs",
        bad={"sdk/lib/rust/x-rust/src/lib.rs": _PLACE_NULL_BAD},
        good={"sdk/lib/rust/x-rust/src/lib.rs": _PLACE_NULL_GOOD},
    ),
    Control(
        name="scan_dead_gate_vs_c",
        script="tools/vibeos-lint/src/rules/dead_gate_vs_c.rs",
        bad={"sdk/lib/rust/x-rust/src/lib.rs": "#[cfg(any())]\nfn f() {}\n"},
        good={"sdk/lib/rust/x-rust/src/lib.rs": "#[cfg(any())] // C: #if 0\nfn f() {}\n"},
    ),
    Control(
        name="scan_entry_point_cc",
        script="tools/vibeos-lint/src/rules/entry_point_cc.rs",
        bad={"bad.rs": _ENTRYCC_BAD},
        good={"good.rs": _ENTRYCC_GOOD},
    ),
    Control(
        name="scan_container_ptr_read",
        script="tools/vibeos-lint/src/rules/container_ptr_read.rs",
        bad={"sdk/lib/rust/x-rust/src/a.rs": _CPR_BAD},
        good={"sdk/lib/rust/x-rust/src/a.rs": _CPR_GOOD},
    ),
    Control(
        name="scan_minmax_narrowing",
        script="tools/vibeos-lint/src/rules/minmax_narrowing.rs",
        bad={"sdk/lib/rust/x-rust/src/a.rs": _MMN_BAD},
        good={"sdk/lib/rust/x-rust/src/a.rs": _MMN_GOOD},
    ),
    Control(
        name="scan_guid_values",
        script="tools/vibeos-lint/src/rules/guid_values.rs",
        bad={
            "sdk/include/psdk/shlguid.h": _GUID_SDK,
            "sdk/lib/rust/x-rust/src/a.rs": _GUID_RS.format(d1="0x000214D4"),
        },
        good={
            "sdk/include/psdk/shlguid.h": _GUID_SDK,
            "sdk/lib/rust/x-rust/src/a.rs": _GUID_RS.format(d1="0x000214D2"),
        },
    ),
    Control(
        name="scan_local_overlength",
        script="tools/vibeos-lint/src/rules/local_overlength.rs",
        bad={"vol.rs": _OVERLEN_BAD},
        good={"vol.rs": _OVERLEN_GOOD},
    ),
    Control(
        name="scan_proc_esrch",
        script="tools/vibeos-lint/src/rules/proc_esrch.rs",
        bad={"tools/alive.py": _PROCESRCH_BAD},
        good={"tools/alive.py": _PROCESRCH_GOOD},
    ),
    Control(
        name="scan_dead_seh_handlers",
        script="tools/vibeos-lint/src/rules/dead_seh_handlers.rs",
        bad={
            "ntoskrnl/ps/state.c": _DEADSEH_C,
            "sdk/lib/rust/ps-rust/src/state.rs": _DEADSEH_BAD,
        },
        good={
            "ntoskrnl/ps/state.c": _DEADSEH_C,
            "sdk/lib/rust/ps-rust/src/state.rs": _DEADSEH_GOOD,
        },
    ),
    Control(
        name="scan_mingw_c_vtable",
        script="tools/vibeos-lint/src/rules/mingw_c_vtable.rs",
        bad={"probe.c": _MINGWVT_BAD},
        good={"probe.c": _MINGWVT_GOOD},
    ),
    Control(
        name="scan_uncalled_ctor_hook",
        script="tools/vibeos-lint/src/rules/uncalled_ctor_hook.rs",
        bad={"page.rs": _CTORHOOK_BAD},
        good={"page.rs": _CTORHOOK_GOOD},
    ),
    Control(
        name="scan_cdecl_alias",
        script="tools/scan_cdecl_alias.py",
        argv=["--lint"],
        bad={"bridge.c": _CDECL_ALIAS_BAD},
        good={"bridge.c": _CDECL_ALIAS_GOOD},
    ),
    Control(
        name="scan_unaligned_wide",
        script="tools/scan_unaligned_wide.py",
        argv=["--lint"],
        bad={"bad.rs": _UNALIGNED_WIDE_BAD},
        good={"good.rs": _UNALIGNED_WIDE_GOOD},
    ),
    Control(
        name="scan_wide_byte_copy",
        script="tools/scan_wide_byte_copy.py",
        argv=["--lint"],
        bad={"bad.rs": _WIDEBYTE_BAD},
        good={"good.rs": _WIDEBYTE_GOOD},
    ),
    Control(
        name="scan_typed_byte_copy",
        script="tools/scan_typed_byte_copy.py",
        argv=["--lint"],
        bad={"bad.rs": _TYPEDBYTE_BAD},
        good={"good.rs": _TYPEDBYTE_GOOD},
    ),
    Control(
        name="scan_noop_goto",
        script="tools/scan_noop_goto.py",
        argv=["--lint"],
        bad={"bad.rs": _NOOPGOTO_BAD},
        good={"good.rs": _NOOPGOTO_GOOD},
    ),
    Control(
        name="scan_irql_balance",
        script="tools/scan_irql_balance.py",
        argv=["--lint"],
        summary_workspace=True,
        bad={"bad.rs": _IRQL_BAD},
        good={"good.rs": _IRQL_GOOD},
    ),
    Control(
        name="scan_extern_decl_drift",
        script="tools/scan_extern_decl_drift.py",
        argv=["--lint"],
        bad={
            "probe-rust/Cargo.toml": '[package]\nname = "probe-rust"\n',
            "probe-rust/src/a.rs": _DECL_DRIFT_BAD_A,
            "probe-rust/src/b.rs": _DECL_DRIFT_BAD_B,
        },
        good={
            "probe-rust/Cargo.toml": '[package]\nname = "probe-rust"\n',
            "probe-rust/src/a.rs": _DECL_DRIFT_GOOD_A,
            "probe-rust/src/b.rs": _DECL_DRIFT_GOOD_B,
        },
    ),
    Control(
        name="scan_com_double_release",
        script="tools/scan_com_double_release.py",
        argv=["--lint"],
        bad={"src/bad.rs": _COMREL_BAD},
        good={"src/good.rs": _COMREL_GOOD},
    ),
    Control(
        name="scan_ob_refcount",
        script="tools/scan_ob_refcount.py",
        argv=["--lint"],
        slow=True,
        bad={"bad.rs": _OBREF_BAD},
        good={"good.rs": _OBREF_GOOD},
    ),
    Control(
        name="scan_bugcheck_stubs",
        script="tools/scan_bugcheck_stubs.py",
        bad={
            "drivers/foo/rust_cohab_stub.c": _STUBS_BAD_C,
            "drivers/foo/foo.h": _STUBS_HEADER,
            "sdk/lib/rust/foo-rust/src/lib.rs": _STUBS_BAD_RS,
        },
        good={
            "drivers/foo/rust_cohab_stub.c": _STUBS_GOOD_C,
            "drivers/foo/foo.h": _STUBS_HEADER,
            "sdk/lib/rust/foo-rust/src/lib.rs": _STUBS_GOOD_RS,
        },
    ),
    Control(
        # scrrun delete_folder (2026-12-10): `if 0 == 0 { break; }` in front of the do-while's
        # FindNextFileW test, so only `.` was ever seen and DeleteFolder failed on any
        # non-empty folder. A trailing constant break is a do-while(0) exit, and is fine.
        name="scan_loop_const_exit",
        script="tools/vibeos-lint/src/rules/loop_const_exit.rs",
        bad={
            "filesystem.rs": "fn f() {\n    loop {\n        work();\n        if 0 == 0 {\n"
            "            break;\n        }\n        if FindNextFileW(f, p) == 0 {\n"
            "            break;\n        }\n    }\n}\n"
        },
        good={
            "filesystem.rs": "fn f() {\n    loop {\n        work();\n"
            "        if FindNextFileW(f, p) == 0 {\n            break;\n        }\n    }\n}\n"
        },
    ),
    Control(
        # fusion GetCachePath (2026-12-10): a local `fn swprintf(buf, n, fmt, ...)` import bound
        # msvcrt's legacy (buf, fmt, ...) export, which read MAX_PATH as the format pointer.
        name="scan_swprintf_iso_import",
        script="tools/vibeos-lint/src/rules/swprintf_iso_import.rs",
        bad={
            "fusion.rs": 'extern "C" {\n'
            "    fn swprintf(buffer: *mut u16, n: usize, format: *const u16, ...) -> i32;\n}\n"
        },
        good={
            "fusion.rs": 'extern "C" {\n    #[link_name = "_snwprintf"]\n'
            "    fn swprintf(buffer: *mut u16, n: usize, format: *const u16, ...) -> i32;\n}\n"
        },
    ),
    Control(
        # MmGetSegmentRmap (2026-12-18): the C's MM_SEGMENT_INDELETE test was parked in a comment
        # beside a literal `false`, so page-out could revive a segment that was being freed. The
        # good half keeps a bare `if false`, which is usually a faithful `if (0)`.
        name="scan_stubbed_condition",
        script="tools/vibeos-lint/src/rules/stubbed_condition.rs",
        bad={
            "rmap.rs": "fn f() -> u32 {\n"
            "    if /* TODO: _CACHE_SECTION_PAGE_TABLE not in bindgen */ false {\n"
            "        return 0;\n    }\n    1\n}\n"
        },
        good={
            "rmap.rs": "fn f(flags: u32) -> u32 {\n    if flags & 4 != 0 {\n"
            "        return 0;\n    }\n    if false {\n        return 2;\n    }\n    1\n}\n"
        },
    ),
    Control(
        # KeIsExecutingDpc (2026-12-18): the PRCB fetch and the field read are two steps, so a
        # thread migrated between them read another CPU's DpcRoutineActive -> BUGCHECK 0x5.
        name="scan_prcb_unpinned",
        script="tools/vibeos-lint/src/rules/prcb_unpinned.rs",
        bad={"dpc.rs": "unsafe fn f() -> u8 {\n    (*KeGetCurrentPrcb()).DpcRoutineActive\n}\n"},
        good={"dpc.rs": "unsafe fn f() -> u8 {\n    (*pinned_prcb()).DpcRoutineActive\n}\n"},
    ),
    Control(
        # pinned_prcb (2026-12-19): Intel-syntax `pushf` is the 16-bit form on i386, so the 4-byte
        # pop beside it shifted the stack by two and every i386 boot died at kernel handoff.
        name="scan_bare_pushf",
        script="tools/vibeos-lint/src/rules/bare_pushf.rs",
        bad={"cpu.rs": 'unsafe fn f() {\n    asm!("pushf", "pop eax");\n}\n'},
        good={"cpu.rs": 'unsafe fn f() {\n    asm!("pushfd", "pop eax");\n}\n'},
    ),
    Control(
        # hal pcibus.rs (2026-12-19): an empty local KeAcquireSpinLockAtDpcLevel shadowed the real
        # one, so halmp.dll never took HalpPCIConfigLock around a two-step CF8/CFC access.
        name="scan_empty_lock_primitive",
        script="tools/vibeos-lint/src/rules/empty_lock_primitive.rs",
        bad={"pcibus.rs": "unsafe fn KeAcquireSpinLockAtDpcLevel(_l: *mut usize) {}\n"},
        good={
            "pcibus.rs": "unsafe fn KeAcquireSpinLockAtDpcLevel(l: *mut usize) { kx_acquire(l) }\n"
        },
    ),
    Control(
        # MmFreeDriverInitialization (2026-12-21): translated to an empty body, so no driver's INIT
        # pages were ever freed, and nothing said so.
        name="scan_empty_export",
        script="tools/vibeos-lint/src/rules/empty_export.rs",
        bad={
            "sysldr.rs": "#[no_mangle]\npub unsafe fn MmFreeDriverInitialization(_e: *mut u8) {}\n"
        },
        good={
            "sysldr.rs": "// EMPTY-BY-DESIGN: the C is empty too\n"
            "#[no_mangle]\npub unsafe fn MmFreeDriverInitialization(_e: *mut u8) {}\n"
        },
    ),
]

# Lints deliberately NOT fixture-driven, each with the reason. Anything absent
# from both this set and CONTROLS fails test_every_lint_is_accounted_for.
UNCOVERED: dict[str, str] = {
    "engine_replay_targets": (
        "it is a native Rust rule that reads the whole tree (reactos-link's engine_lib arms, "
        "every CMakeLists.txt/*.cmake, every cell build.rs and the generator's constants.json), "
        "so it takes no --path fixture. Its fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/engine_replay_targets.rs: an INTERFACE-only replayed "
        "target (`engine:wine`, `engine:c:<t>`, a c_from_compile_db target) and an undefined "
        "c_from_compile_db target must be flagged; a sourced target, a `${n}_shims` template "
        "family, `engine:crate:` and a target no CMakeLists spells literally must not."
    ),
    "hidden_translation_module": (
        "it is a native Rust rule with no Python script for a Control to run. Its fixtures are "
        "the unit tests in tools/vibeos-lint/src/rules/hidden_translation_module.rs: a "
        "commented-out mod whose file exists (beside lib.rs and beside a child module's stem) "
        "must be flagged; a missing file, a live mod and a nolint must not."
    ),
    "smoke_markers_pinned": (
        "it reads two fixed vibeos-test sources, not a fixture tree. Its unit tests in "
        "tools/vibeos-lint/src/rules/smoke_markers_pinned.rs check the real tree passes, a "
        "dropped milestone and a lowered boot marker are flagged, and a moved config errors."
    ),
    "lint_rules_accounted": (
        "it reads this file, not a fixture tree: its unit tests in "
        "tools/vibeos-lint/src/rules/lint_rules_accounted.rs feed it a ledger with Controls, "
        "UNCOVERED keys and a decoy dict, and one with no UNCOVERED block, which must error."
    ),
    "vendor_patch_fresh": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/vendor_patch_fresh.rs: an edit inside a patched region "
        "and a header naming a directory that moved must be flagged; a tree still carrying "
        "its patch must not."
    ),
    "scan_asm_memory_order": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/asm_memory_order.rs: each listed instruction with nomem, "
        "readonly or pure must be flagged, also behind a label, a macro's register or a second "
        "options(); without one of them, and for a plain read, it must not."
    ),
    "scan_smp_blocks": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/smp_blocks.rs: a CONFIG_SMP block without a cfg in the "
        "Rust, in one of several definitions, behind a forwarder or outside any function must "
        "be flagged; a translated one, a declaration and an ASSERT must not."
    ),
    "scan_rc_language": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/rc_language.rs: a misspelt, hyphenated or undefined "
        "LANGUAGE_ name in an #if must be flagged; a defined one, a LANGUAGE statement and a "
        "comment must not."
    ),
    "scan_interlocked_plain_store": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/interlocked_plain_store.rs: iomgr's plain-store "
        "IoSetCancelRoutine, a += / indexed / ptr::write_volatile store must be flagged, also "
        "under a comment saying atomic; an Atomic*/asm!/spin-locked body, a delegation and an "
        "extern declaration must not."
    ),
    "scan_token_entries": (
        "Native Rust controls in tools/vibeos-lint/src/rules/token_entries.rs exercise reviewed "
        "entries and forwarded tokens, wrong ABI or level, helper mints, aliases and duplicates."
    ),
    "scan_guard_drop_late": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/guard_drop_late.rs: rmap.rs's pool free and pagfault.rs's "
        "rebalance wait after a [guard-drop] marker must be flagged; a drop(), a return/"
        "continue, a macro statement, a tail expression and the block's end must not."
    ),
    "scan_rpc_unguarded_lock": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/rpc_unguarded_lock.rs: samsrv's bare SamrCloseHandle must "
        "be flagged, also right after a guarded function; a try_finally/locked/with_* body, an "
        "[unguarded-lock] reason, an extern declaration and commented-out C must not."
    ),
    "scan_inf_reg_names": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/scan_inf_reg_names.rs: a Cyrillic key and one through a "
        "localized string must be flagged; value names, data and comments must not, and no HK "
        "lines at all is NO_REFERENCE rather than a silent pass."
    ),
    "scan_inf_unbuilt_dlls": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/scan_inf_unbuilt_dlls.rs: syssetup.inf's "
        "uiautomationcore.dll (unbuilt on every arch) and a wbem DLL missing on one arch must "
        "be flagged, a section no RegisterDlls names must not, and an empty reference is "
        "NO_REFERENCE rather than a silent pass."
    ),
    "scan_unlocked_static_list": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/unlocked_static_list.rs: an unlocked insert on a static "
        "head (also through an alias), a helper with one unlocked caller and a runtime "
        "`PiInitializeDevNode` caller must be flagged; a lock in the function or in every "
        "caller, a boot-phase init caller, an interlocked op, a nolint, a field head and a "
        "non-mut static must not."
    ),
    "scan_shared_system_time": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/shared_system_time.rs: usbport's `*(SharedSystemTimePtr() "
        "as *mut ULONG64)` and classpnp's zeroed `SharedSystemTime` static must be flagged, a "
        "read_unaligned read and ke_query_system_time() must not."
    ),
    "scan_devobj_as_extension": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/devobj_as_extension.rs: classpnp's `Fdo as "
        "PFUNCTIONAL_DEVICE_EXTENSION` must be flagged, `(*Fdo).DeviceExtension as ...` and a "
        "nolint must not."
    ),
    "scan_assert_negated_vs_c": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/assert_negated_vs_c.rs: fastfat's negated VerifyThread "
        "NT_ASSERT must be flagged, the faithful one must not, and neither must another "
        "module's same-named C function."
    ),
    "scan_case_vs_c": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/case_vs_c.rs: ConsoleControlDispatcher's arms 0, 2, 5 and 6 "
        "with none for CTRL_LAST_CLOSE_EVENT must be flagged; every case by number or by name "
        "must not."
    ),
    "scan_mask_vs_c": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/mask_vs_c.rs: PspDeleteProcess's Flags & 0x1 where the C "
        "reads HasAddressSpace must be flagged; 0x40000, a mask of unknown value and a field "
        "that is not flags must not."
    ),
    "scan_assign_literal_vs_c": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/assign_literal_vs_c.rs: PspExitThread's Type = 0x04 where "
        "the C has LPC_CLIENT_DIED must be flagged; 6, the name itself, a C variable and a `let` "
        "must not."
    ),
    "scan_compare_const_vs_c": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/compare_const_vs_c.rs: crypt32's CertAddStoreToCollection "
        "comparing the store type with E_INVALIDARG must be flagged, the faithful "
        "StoreTypeCollection body must not."
    ),
    "scan_sizeof_vs_c": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/sizeof_vs_c.rs: crypt32's CRYPT_CopyChainToElement sizing "
        "CERT_CHAIN_CONTEXT for a CertificateChain must be flagged, the faithful body must not, "
        "and neither must a C sizeof(var) the Rust spells as the variable's type; dbghelp's "
        "pe_map_file sizing IMAGE_SECTION_HEADER for sizeof(fmap->u.pe.sect[0]), an anonymous "
        "struct whose first member it is, must be flagged, the bindgen struct or a non-first "
        "member must not, and neither must sizeof(szStr[0]) of a TCHAR array."
    ),
    "scan_loop_invariant_cond": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/loop_invariant_cond.rs: strmbase's enum_media_types_Next "
        "(a counted while that lost C's ++i, with a break inside) and ntobjshex's Skip(celt) "
        "must be flagged; a step, a &mut / &raw mut borrow, a macro naming the counter, the "
        "other operand moving, and conditions over derefs, fields, calls or statics must not."
    ),
    "scan_wide_enum": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/wide_enum.rs: an enum with -1 beside 0x80000000 or "
        "0xFFFFFFFF must be flagged, also across #if lines; an all-unsigned enum, an (int) "
        "cast, a commented-out value and a `wide-enum:` reason must not."
    ),
    "scan_hresult_multi_eval": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/hresult_multi_eval.rs: a call handed to "
        "__HRESULT_FROM_WIN32 and a lowered macro_rules! HRESULT_FROM_WIN32 that repeats $p0 "
        "must be flagged; a constant, GetLastError(), the #define itself and a `let`-bound "
        "macro must not."
    ),
    "scan_guid_alias_vs_c": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/guid_alias_vs_c.rs: msxml3's DOMDocument_version naming "
        "CLSID_DOMDocument in a TU that includes msxml2.h must be flagged; naming "
        "CLSID_DOMDocument2, an #undef TU, or a crate re-export must not; and a crate "
        "re-export used in an #undef TU must be flagged."
    ),
    "scan_move_vs_nonoverlapping": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/move_vs_nonoverlapping.rs: classpnp's RtlMoveMemory "
        "lowered to copy_nonoverlapping must be flagged, a kept ptr::copy or a nolint must not, "
        "and neither must another module's same-named C function."
    ),
    "scan_copy_helper_nonoverlapping": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/copy_helper_nonoverlapping.rs: an RtlCopyMemory helper "
        "built on copy_nonoverlapping must be flagged, a ptr::copy helper, a nolint, a comment "
        "naming it, and an ordinary function's own disjoint copy must not."
    ),
    "scan_rpc_own_blocks": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/rpc_own_blocks.rs: a field set to an address inside the "
        "reply's block, in four shapes, must be flagged; a client's block, a block that stays "
        "in the function, separate blocks, a comment and a nolint must not."
    ),
    "scan_own_eh_personality": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/own_eh_personality.rs: a definition under either "
        "no_mangle spelling or an export_name must be flagged; the shared crate, an extern "
        "crate line and a comment must not."
    ),
    "scan_checked_copy_in_try": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/checked_copy_in_try.rs: a std copy in a try_except body "
        "must be flagged; the Rtl copy, a filter's own copy, a try_finally, a comment and a "
        "nolint must not."
    ),
    "scan_shadowed_c_define": (
        "it is a native Rust rule with no Python script for a Control to run. Its known-bad "
        "and known-good fixtures are the unit tests in "
        "tools/vibeos-lint/src/rules/shadowed_c_define.rs: balmgr's invented "
        "THREAD_BOOST_PRIORITY = 23 must be flagged, its fix through a Rust local must not, "
        "and neither must another module's same-named macro."
    ),
    "clib_recipes_fresh": (
        "it derives every recipe from the configured build-<arch>/compile_commands.json, which a "
        "fixture directory does not have. Its behaviour was driven on a real tree when it "
        "landed: one recipe edited (-std=gnu99 -> gnu11) is reported `differs from cmake's "
        "compile`, `tools/codegen cargo-cell --clib-recipes` restores it, and the six recipes "
        "of libraries that became Rust crates (scrnsave, dmilib, udmihelp, blrtl, aux_klib, nt) "
        "are reported `no cell links this library` until the writer removes them."
    ),
    "generated_manifests_fresh": (
        "it compares the committed manifests with what the configured build-<arch> derives, "
        "which a fixture directory does not have. Driven on a real tree when it landed: the "
        "tree at 2a927d4d28f (cells converted, manifests not regenerated) reported all three "
        "cell and media manifests stale, and 9b71f2c02ec reported none."
    ),
    "scan_rust_notices": (
        "it is a native Rust rule with no Python script for a Control to run. Its cases are unit "
        "tests: tools/vibeos-codegen/src/rust_notices.rs has a lost, an edited, an outdated and "
        "a good notice, a file that is gone and C deleted since; "
        "tools/vibeos-lint/src/rules/rust_notices.rs has what counts as a new translation."
    ),
    "scan_retired_c_edit": (
        "it is a native Rust rule that judges a branch's commits, which no --path fixture has. Its "
        "cases are the unit tests in tools/vibeos-lint/src/rules/retired_c_edit.rs, each a small "
        "git repository: a fix in the C alone, two branches that cross in either order and in one "
        "batch, and a port, a comment, a stated reason and a flip after the fix, which pass. "
        "Replayed on 24dbdad6614, which merged winmm's flip with a fix to its C, it names both."
    ),
    "winetest_pairs_fresh": (
        "its known-good input is the generator's own output, which a fixture would have to "
        "freeze a copy of; the renderer's cases (import/com/replace reach, forwarders, skips, "
        "C-only timeouts, refusals) are unit tests in tools/vibeos-codegen/src/payload/pair.rs, "
        "and the committed manifest is rendered by its the_committed_manifest_loads_and_renders "
        "test. Driven on a real tree when it landed: a hand edit to one generated build.sh is "
        "reported `differs from its manifest entry`, a deleted one `missing`, and "
        "`tools/codegen winetest-pair --all` restores both."
    ),
    "guid_libs_fresh": (
        "it regenerates the GUID data crates from the C `<lib>_c` archives of the configured "
        "build-<arch>, which a fixture directory does not have. Driven on a real tree when it "
        "landed: one byte of a dmoguids GUID changed in its defs.rs is reported `stale, not what "
        "the C reference archives generate`, `tools/codegen guid-lib --all --write` restores "
        "it, and a build whose `_c` archives were never made is reported `cannot judge`. Its "
        "reader's refusals (a non-16-byte symbol, relocations, two values for one name) are "
        "unit tests in tools/vibeos-codegen/src/guidlib.rs."
    ),
    "table_len_vs_c": (
        "it pairs each Rust file with its same-stem C twin from the whole tree's C index, which a "
        "fixture directory does not build. Positive (button.rs's 12-entry tables beside "
        "MAX_BTN_TYPE = 16), negative (the macro length, a matching literal, nolint, no Rust "
        "value for the macro) and ambiguity (a name the C declares twice) controls are unit tests "
        "in tools/vibeos-lint/src/rules/table_len_vs_c.rs. Driven on the real tree when it "
        "landed: 0 findings, and the pre-fix button.rs put back flags both tables."
    ),
    "cell_spec_enforced": (
        "it lists the tree's CMake files with `git ls-files`, which a fixture directory is not. "
        "Its positive control (a cell linking without its non-empty spec) and negative controls "
        "(the same cell with `.spec2def`, an empty spec, a spec that is not the module's own) "
        "are unit tests in tools/vibeos-lint/src/rules/cell_spec_enforced.rs. Driven on the "
        "real tree when it landed: 0 findings over 672 cells, libxslt exempt with 242 exports "
        "== 242 spec lines."
    ),
    "cmake_linked_modules": (
        "it lists the link edges of the configured build-<arch>/build.ninja, which a fixture "
        "directory does not have. Driven on a real tree when it landed: the 168 i386 modules "
        "cmake links (241 on amd64/arm64) are the baseline, and the rustconv `_c` oracle "
        "builds are excluded."
    ),
    "scan_cmake_linked_rust": (
        "it models modules from build-amd64/build.ninja and the tree's own CMakeLists through "
        "cargo_cell_gen.survey, so a fixture directory has nothing to survey. The labelling is "
        "driven directly in tools/test_cargo_cell_gen.py: a module the generator accepts must "
        "read `(convertible)` and a refused one `(refused)`, with a nonzero exit while any remain."
    ),
    "scan_const_vs_clang": (
        "it asks clang for each value under the module's real compile command from the "
        "configured build-<arch>/compile_commands.json, which a fixture directory does not "
        "have. Its parsing, folding, width normalisation, generated-block exclusion and "
        "diagnostic reading are unit tests in tools/vibeos-lint/src/rules/const_vs_clang.rs; "
        "driven on the real tree when it landed, it flagged umpnpmgr's PROCESS_ALL_ACCESS "
        "(0x1FFFFF, the Vista arm, vs the 0x1F0FFF its _WIN32_WINNT=0x502 compile gets)."
    ),
    "scan_struct_vs_clang": (
        "it needs clang under the module's real compile command from the configured "
        "build-<arch>/compile_commands.json and a cargo check of each crate per arch, which a "
        "fixture directory does not have. Its struct parsing, generated-file and block "
        "exclusion, keyword-escape mapping, record detection, probe lines, rustc read-back and "
        "manifest mirroring are unit tests in tools/vibeos-lint/src/rules/struct_vs_clang.rs."
    ),
    "scan_comment_named_literals": (
        "it asks clang for each labelled name under the module's real compile command from "
        "the configured build-<arch>/compile_commands.json, which a fixture directory does not "
        "have. Its site grammar (trailing `// NAME` and inline `/* NAME */`, prose and "
        "commented-out code excluded) and the modulo-width agreement are unit tests in "
        "tools/vibeos-lint/src/rules/comment_named_literals.rs."
    ),
    "scan_pack_drift": (
        "it maps every flipped module to its crate through the tree's own CMakeLists flip "
        "comments, so a fixture directory has no module to resolve. Driven directly in "
        "tools/vibeos-lint/src/rules/pack_drift.rs against a temporary repo: it must flag "
        "diskpart's "
        "unpacked PARTITION_SECTOR and must not flag a packed one or a struct outside a "
        "pshpack region."
    ),
    "scan_generator_inputs": (
        "covered in tools/vibeos-lint/src/rules/generator_inputs.rs on a temporary tree: it must "
        "flag a NINJA_RULE whose C file is gone or that no CMake file compiles, and a named path "
        "that does not exist, and not win32k-sys's flags_probe.c form."
    ),
    "scan_typedef_align": (
        "covered in tools/vibeos-lint/src/rules/typedef_align.rs, header against island: it must "
        "flag a type that lost `typedef __ALIGNED(16) struct _W` in each spelling, and not one "
        "whose C aligns the struct or a field."
    ),
    "scan_ptr_typedef_indirection": (
        "its pairing is body_audit's -- every module whose CMakeLists links a Rust crate, its "
        "flipped-out TUs (from the build's compiled-TU set) against its crates' sources -- so a "
        "fixture directory has no module to resolve. The decision is findings_for(c_body, "
        "rust), driven directly in tools/vibeos-lint/src/rules/ptr_typedef_indirection.rs: "
        "it must flag "
        "usetup's `*mut PFILEPATHS_W` FileCopyCallback shape at its line, and must not flag a "
        "genuine `PFOO *x` or a nolint line."
    ),
    "scan_hresult_literals": (
        "its oracle is the C module scan_invented_constants.c_dirs_for() finds for a crate in "
        "the real tree, so a fixture directory has no crate to map. The decision is "
        "scan_files(rs_files, c_dirs, names), driven directly in "
        "tools/vibeos-lint/src/rules/hresult_literals.rs with an explicit C fixture: it must flag "
        "ole32's "
        "STG_E_TOOMANYOPENFILES-for-READFAULT shape and must not flag a value the C function "
        "returns, a named const, a nolint line, an extern declaration, or an NTSTATUS function."
    ),
    # Already have dedicated suites (the prototypes this harness generalizes).
    "scan_wide_literals": "covered by Rust wide_literals fixtures, including all 20 Python cases",
    "verify_c_signatures": "covered by tools/vibeos-lint/src/rules/verify_c_signatures.rs",
    "marshalgen_audit": "covered by native layout/prototype controls and test_rustlints.py",
    "verify_svc_numbering": "covered by native verify_svc_numbering.rs parser controls",
    # Both compare a translated Rust module against the C it came FROM, so neither walks a
    # tree the fixture-dir driver above can substitute — they need a .c/.rs PAIR (or, for
    # the ctype tables, ctype.c plus the compiled object as the oracle). Same shape as the
    # --cmake/--ramdisk case below. Dedicated suites instead, each with a real positive
    # control taken from the defect that motivated the tool:
    "verify_translation_literals": (
        "covered by tools/vibeos-lint/src/rules/verify_translation_literals.rs — positive control "
        'is undname.c\'s `case \'C\': "pascal"` shipping as "__stdcall", plus negatives for '
        "each way a faithful translation legitimately SPELLS a literal differently"
    ),
    "verify_ucrtbase_cohab": (
        "covered by tools/vibeos-lint/src/rules/verify_ucrtbase_cohab.rs (11 tests) — positive "
        "control is the "
        "one-line accident the crate split exists to prevent, `crt-shared-cargo` depending on "
        "`msvcrt-crt-rust`, plus the transitive form; negatives are the correct wiring and a "
        "`[features]` entry that NAMES a crate without depending on it. Not a fixture-dir "
        "control because the lint reads a dependency GRAPH and an nm'd archive, neither of "
        "which the tree-walking driver above can express"
    ),
    "scan_wow64_wide_out": (
        "a native Rust rule with no Python script for a Control to run. Its controls are the unit "
        "tests in tools/vibeos-lint/src/rules/wow64_wide_out.rs: positive = an HIMC array and a "
        "SIZE_T slot behind a flat thunk; negatives = the same array behind a manual thunk, and "
        "pointers to same-width data"
    ),
    "wow64_thunk_coverage": (
        "a native Rust rule with no Python script for a Control to run. Its controls are the unit "
        "tests in tools/vibeos-lint/src/rules/wow64_thunk_coverage.rs: positive = a `Thunk: None` "
        "entry with no Wow64ManualDispatch case; negatives = an entry with a thunk and one with a "
        "manual case; and a table that parses to nothing is an error, never a clean bill"
    ),
    "gen_ctype_tables": (
        "covered by tools/test_gen_ctype_tables.py (9 tests) — positive control is prove() "
        "exiting on ONE wrong byte in 257, which is the claim the whole generator rests on"
    ),
    # Audits a PAIR of specific named files (--cmake / --ramdisk), not a tree, so the
    # fixture-dir driver above cannot express it. Controls are the same shape and live
    # in tests/qemu/cli/test_cli_units.py::test_boot_media_drift_* (5 tests): positive
    # = the real #71 bug, a hive on the livecd and absent from the ramdisk; negatives =
    # both media agreeing, and the BCD hive staged to efi/boot which it must NOT demand.
    # It also self-checks for the dead-matcher failure this file exists to prevent: an
    # empty reference set is NO_REFERENCE and a hard failure, never a silent green.
    "scan_boot_media_drift": "covered by tests/qemu/cli/test_cli_units.py (5 tests)",
    # Diffs the WHOLE tree against a checked-in snapshot (tools/cohab-census.txt); it
    # takes no path argument and has no notion of a root, so the fixture-dir driver
    # above cannot express it. The control it needs is the same one in spirit, and it
    # lives in its own suite: remove the single `#` from ntos.cmake's
    # `#${REACTOS_SOURCE_DIR}/ntoskrnl/lpc/reply.c` -- the exact edit a bad merge
    # resolution makes -- and assert the scanner reports CENSUS-REMOVED and exits 1,
    # then restores the file and asserts clean. That is the 2026-09-19 partial-flip
    # shape, which every boot test passed while the guest was dead.
    "cohab_census": (
        "covered by tools/test_cohab_census.py (3 tests) -- positive control is "
        "uncommenting a real flipped source line in ntoskrnl/ntos.cmake"
    ),
    # Need a real build tree / toolchain, not a fixture dir.
    "shellcheck": "third-party binary; upstream-tested",
    "py-syntax": "stdlib compileall; liveness is not in question",
    "ruff": "third-party linter over our python; check-tooling runs the same roots",
    "scan_nightly_surface": "no positional path arg; scans a fixed workspace root",
    "scan_cache_key_env": (
        "fixed workspace roots; flag/no-flag fixtures are unit tests in "
        "tools/vibeos-lint/src/rules/cache_key_env.rs"
    ),
    "verify_conv_macros": "needs a populated sdk/include header tree",
    "verify_lost_exports": "needs matching .spec + crate layout",
    "verify_ffi": "needs the whole workspace to resolve cross-crate ABI",
    "verify_constants": "needs the C header catalog; see test_verify_constants_ctlcode.py",
    "verify_constants_enums": "same catalog dependency as verify_constants",
    "verify_tables": "source pairing fixtures: tools/vibeos-lint/src/rules/verify_tables.rs",
    "verify_match_consts": "needs the C header catalog",
    "verify_signatures": "native parser/AST/Unicode controls; real parity needs generated headers",
    "scan_cc_mismatch": (
        "main() scans a fixed workspace root, so the subprocess harness cannot drive it — "
        "but scan_crate()/fix_crate() take a crate dir, and are covered by direct import at "
        "the bottom of this file. That gap let a WRITE-CAPABLE --fix ship untested."
    ),
    "scan_import_cc": (
        "main() resolves its oracle from the WHOLE repo — every .spec plus every "
        "add_importlibs() — so a fixture directory has nothing to be judged against. "
        "scan_crate()/read_spec()/crate_link_set()/c_defines() all take their inputs as "
        "arguments and are driven with synthetic specs in tools/vibeos-lint/src/rules/import_cc.rs "
        "(15 tests), which pins each of the six blind spots its first whole-tree run had."
    ),
    "scan_raw_uart_writes": (
        "main() walks the real tree, but the decision is scan_text(), a pure function "
        "over a string, driven directly in tools/vibeos-lint/src/rules/raw_uart_writes.rs. "
        "Its fire "
        "cases are the three shapes the 87 real stores took when it landed; its must-not "
        "cases pin the nearest-binding rule that keeps an unrelated `u` from being "
        "reported, plus comments, strings and comparisons."
    ),
    "scan_ptr_highword_mask": (
        "main() walks the real tree, but the decision is scan_text(), a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/ptr_highword_mask.rs. Its "
        "fire cases are "
        "the two shapes that shipped (a declared-usize identifier, an `as usize` cast); its "
        "must-not cases pin the u32 rop, the version DWORD, the call-proc `== 0xFFFF0000` "
        "form, the fixed `& !0xFFFF` form and C quoted in a comment."
    ),
    "scan_null_out_param": (
        "main() walks the real tree, but the decision is scan_code(), a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/null_out_param.rs. Its fire "
        "case is the shape that shipped (NtFilterToken's HandleInfo); its must-not cases pin "
        "assignment, a &mut borrow, a macro cursor, an is_null-only use and function scope."
    ),
    "scan_cpp_vtbl_ahead_of_com": (
        "main() walks the real tree, but the decision is scan_code(), a pure function over a "
        "generated cpp_classes.rs, driven directly in "
        "tools/vibeos-lint/src/rules/cpp_vtbl_ahead_of_com.rs. Its fire cases are the shape "
        "that shipped (shlwapi's CBasePropertyBag) and the through-a-module-base case "
        "(ntobjshex's folders); its must-not cases pin the fixed layout and a CWindow dialog."
    ),
    "scan_island_abi_normalized": (
        "the decision is findings(), a pure function over (path, text) pairs that reproduces "
        "normalize_island_abi.py's dry-run count, driven directly in "
        "tools/vibeos-lint/src/rules/island_abi_normalized.rs. Its fire cases are the shapes "
        "that shipped (ping's stdcall/C alias twins, usbhub's rustfmt-wrapped alias chain, "
        "msv1_0's field typed by a bare alias); its must-not cases pin normalized and genuinely "
        "cdecl slots, a field read as a parameter, host-harness crates, banner-less per-arch "
        "files and wdfldr's pointer-to-table."
    ),
    "scan_cpp_unchecked_downcast": (
        "main() walks the real tree, but the decision is scan_code(), a pure function over a "
        "module beside a generated cpp_classes.rs, driven directly in "
        "tools/vibeos-lint/src/rules/cpp_unchecked_downcast.rs. Its fire case is the shape that "
        "shipped (devmgr's GetSelectedNode() as *mut CDeviceNode); its must-not cases pin the "
        "helper call, a class with no helper, a comment, a nolint and a longer name; run() pins "
        "that each crate is held only to its own helpers."
    ),
    "scan_variant_scalar_as_ptr": (
        "main() walks the real tree, but the decision is scan_code(), a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/variant_scalar_as_ptr.rs. Its "
        "fire cases are the shape that shipped (CRegPropertyBag::Write's V_UI4) and V_BOOL; its "
        "must-not cases pin addr_of!, &, a pointer accessor (V_BSTR), an integer cast, a "
        "comment and a nolint."
    ),
    "scan_shallow_sid_array_copy": (
        "main() walks the real tree, but the decision is scan_code(), a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/shallow_sid_array_copy.rs. Its "
        "fire cases are the shape that shipped (SepPerformTokenFiltering) and RtlCopyMemory; "
        "its must-not cases pin memmove within one array, another element type, "
        "RtlCopySidAndAttributesArray and a commented-out copy."
    ),
    "scan_queued_lock_plain_acquire": (
        "main() walks the real tree, but the decision is scan_code(), a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/queued_lock_plain_acquire.rs. "
        "Its fire cases are the line that shipped (iomgr's SpinLockGuard on ApcQueueLock) and "
        "a multi-line KeAcquireSpinLock on ProcessLock; its must-not cases pin the queued "
        "helpers, plain locks on other fields, a comment and a function definition."
    ),
    "scan_wow64_handle_zext": (
        "main() walks the real tree, but the decision is scan_text(), a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/wow64_handle_zext.rs. Its fire "
        "cases are the shape four wow64-rust thunks had (`as ULONG_PTR as HANDLE`, and via "
        "usize as HWND); its must-not cases pin the sign-extending fix, module handles and "
        "pointers (addresses, which zero-extend) and the shape quoted in a comment."
    ),
    "scan_unsigned_vs_zero": (
        "main() walks the real tree, but the decision is scan_text(), a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/unsigned_vs_zero.rs. Its fire "
        "cases are the always-false shapes (`< 0 as U`, `0 as U > x`), the first of which "
        "shipped in shlwapi's UrlGetPartA; its must-not cases pin the signed fix, shifts, "
        "`> 0`/`== 0`, the always-true range lower bounds, and C quoted in a comment."
    ),
    "scan_fourcc_literals": (
        "main() walks the real tree, but the decision is scan_text(), a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/fourcc_literals.rs. Its fire "
        "case is the "
        "shape that shipped (evr's IMC1/NV11 folds); its must-not cases pin correct folds in "
        "decimal, hex with underscores and a suffix, mmioFOURCC, and a literal with no macro "
        "comment beside it."
    ),
    "scan_match_arm_break": (
        "main() walks the real tree, but the decision is scan_text(), a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/match_arm_break.rs. Its fire "
        "case is mf's "
        "session_check_topology shape (a while loop opening with a match); its must-not cases "
        "pin the once-through `loop { match }` switch idiom, an expression arm, a break of a "
        "loop nested in the arm, and `break;` inside a string."
    ),
    "scan_containing_record_value": (
        "main() walks the real tree, but the decision is scan_text(), a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/containing_record_value.rs. Its "
        "fire cases are the shape that shipped (rpcrt4's impl_from_IRpcStubBuffer, lpVtbl's "
        "value minus offset_of!(.., lpVtbl)) and a double-cast wrapping_sub; its must-not cases "
        "pin addr_of_mut!/&raw mut/& receivers, fastfat's IrpSp->DeviceObject (a pointer TO the "
        "container's member), and a pointer field minus another field's offset."
    ),
    "scan_list_walk_offset": (
        "main() walks the real tree, but the decision is scan_text(), a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/list_walk_offset.rs. Its fire "
        "case is the shape that shipped (rpcrt4's rpcrt4_protseq_sock_get_wait_array, a walk "
        "over .common.protseq_entry stepping by offset_of!(.., common)); its must-not cases pin "
        "the corrected walk and another variable's container arithmetic near the loop."
    ),
    "scan_list_walk_freed_step": (
        "main() walks the real tree, but the decision is scan_text(), a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/list_walk_freed_step.rs. Its "
        "fire cases are the shape that shipped (cabinet's free_folder freeing the file and then "
        "stepping through (*cursor).next) and a HeapFree through a cast; its must-not cases pin "
        "taking next before the free, freeing a member (ks swenum), and a free in a branch."
    ),
    "scan_cmp_polarity_vs_c": (
        "main() walks the real tree, but the decision is scan()/sites(), pure functions over a "
        "Rust text and its C twins, driven directly in "
        "tools/vibeos-lint/src/rules/cmp_polarity_vs_c.rs. Its fire cases are the shape that "
        "shipped (advpack's file_in_list, `!lstrcmpiA` ported as `!= 0`) and a verbatim "
        "`!lstrcmpW(..)` (mapi32 FEqualNames, a bitwise not); its must-not cases pin `== 0`, "
        "`!(.. != 0)`, `(.. != 0) as BOOL ^ 1`, an inverted if with an empty then-arm, a C "
        "`!!cmp`, a C twin that tests the same operand both ways, and nolint."
    ),
    "scan_condition_sense_vs_c": (
        "pairs each Rust function's conditions with its C twin's, so a fixture dir would only "
        "restate its unit tests. tools/vibeos-lint/src/rules/condition_sense_vs_c.rs drives scan() "
        "with every inversion that shipped (gdiplus, mpr, msvfw32, gdi32, fltmc, ws2_32, comctl32, "
        "uxtheme, msi, dhcpcsvc: positives) and with the same conditions in other words, swapped "
        "branches, a while turned into loop and break, another order or number, and nolint "
        "(negatives)."
    ),
    "scan_calloc_elem_type": (
        "main() walks the real tree, but the decision is scan_text(), a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/calloc_elem_type.rs. Its fire "
        "cases are "
        "the shape that shipped (wscript's BSTR array sized in OLECHARs) and a byte array of "
        "pointers; its must-not cases pin matching elements, a pointer-sized table, a void "
        "buffer, a flexible-array tail and C quoted in a comment."
    ),
    "scan_varargs_spec_arity": (
        "main() walks the real tree and its .spec files, but the decision is scan_text() over "
        "a string and a spec map from spec_arities(), both driven directly in "
        "tools/vibeos-lint/src/rules/varargs_spec_arity.rs. Its fire cases are the shape "
        "that shipped "
        "(wscript's count-form swprintf) and a link_name alias; its must-not cases pin the "
        "_snwprintf binding, the legacy two-argument form, non-variadic and unknown names, "
        "and a commented-out declaration."
    ),
    "scan_octal_literals": (
        "main() walks the real tree, but the matcher and the comment/literal tokenizer are "
        "pure functions over a string — scan_text()/strip_noise() — and are driven directly "
        "in tools/vibeos-lint/src/rules/octal_literals.rs (17 tests). A fixture DIRECTORY "
        "would prove "
        "less than those do: every one of this lint's failure modes is a lexical shape "
        "(float exponent, lifetime tick, nested block comment, raw string), and each is "
        "pinned by the shape that actually produced a false positive."
    ),
    "scan_arg_side_effects": (
        "main() walks the real tree and compares against a baseline, but everything that "
        "decides a finding — the comment/string tokenizer, the logical-line joiner, the "
        "enclosing-call walk and the for-clause exclusion — is a pure function over a "
        "string, driven directly in tools/vibeos-lint/src/rules/arg_side_effects.rs (9 tests). Its "
        "positive control is the REAL msvcrt demangler bug spelled across four lines, and "
        "each negative control is a shape that made an earlier draft useless (45 findings "
        "from `for` steps, 53 from prose, 80 from one unbalanced macro)."
    ),
    "scan_const_contradictions": "needs the whole tree (finds one NAME with two VALUES)",
    "scan_const_within_crate": (
        "needs the whole tree's const declarations. The decision, within_crate(), is a pure "
        "function over one dict, driven in tools/vibeos-lint/src/rules/const_contradictions.rs "
        "with userenv's "
        "IDS_PROFILEPATH (0 and 1 in one crate) as the positive control."
    ),
    "scan_const_vs_island": (
        "needs the whole tree's bindgen islands as its oracle. The decision, "
        "island_disagreements(), is a pure function over two dicts, driven in "
        "tools/vibeos-lint/src/rules/const_contradictions.rs with the fsrtl swap "
        "as the positive control."
    ),
    "scan_const_vs_own_island": (
        "needs the whole tree's per-crate islands as its oracle. The decision, "
        "own_island_shadows(), is a pure function over two dicts, driven in "
        "tools/vibeos-lint/src/rules/const_contradictions.rs with atapi's MAX_SLOTS "
        "(16 copied from usbxhci, "
        "its island says 32) as the positive control."
    ),
    "scan_bindgen_padding_index": (
        "a regex over single source lines with no tree model, so a fixture dir would only "
        "restate its unit tests. tools/vibeos-lint/src/rules/bindgen_padding_index.rs drives "
        "scan_text "
        "with the user32 wnd_pti read as the positive control and address-of/offset_of "
        "uses (layout-stable) as negatives, and the full source check asserts the real tree "
        "is clean."
    ),
    "scan_extern_static_width": (
        "pairs the whole tree's C __asm__ definitions with its Rust extern statics, so a "
        "fixture dir would only restate its unit tests. "
        "tools/vibeos-lint/src/rules/extern_static_width.rs "
        "drives c_definitions/scan_rust with fastfat's MAX_LFN_CHARACTERS over-read as the "
        "positive control, equal/narrower/unknown widths as negatives, and asserts the real "
        "tree is clean."
    ),
    "scan_crt_time_width": (
        "reads msvcrt.spec for its per-arch remapped names and scans Rust extern declarations "
        "line by line, so a fixture dir would only restate its unit tests. "
        "tools/vibeos-lint/src/rules/crt_time_width.rs drives remapped/scan with finger's "
        "`time(*mut i64) -> i64` and crt-shared-rust's unconditional `_finddata_t = "
        "_finddata32_t` as positive controls, time_t declarations, explicit _time64 and "
        "cfg'd aliases as negatives, and skips generated islands."
    ),
    "scan_unlocked_list_pop": (
        "a cross-function scan of Rust sources keyed on one list field, so a fixture dir would "
        "only restate its unit tests. tools/vibeos-lint/src/rules/unlocked_list_pop.rs drives "
        "scan with usbport's MapTransferList flush in both argument forms and under a different "
        "lock (positives) and a pop under the producers' lock, a commented-out acquire, and a "
        "list nobody inserts under a lock (negatives)."
    ),
    "scan_cpp_secondary_base_cast": (
        "pairs each cppapp class's `__baseK` layout with the `this` subobject casts in its "
        "impl blocks, crate by crate, so a fixture dir would only restate its unit tests. "
        "tools/vibeos-lint/src/rules/cpp_secondary_base_cast.rs drives run with portcls's "
        "CPortTopology answering IID_IPortEvents/IID_ISubdevice and passing PcNewRegistryKey "
        "the primary `__base0.__base0` (positives), the corrected subobjects, and zipfldr's "
        "IShellFolder reached through its IShellFolder2 field (negatives)."
    ),
    "scan_nt_version_sync": (
        "compares two fixed files (sdk/include/reactos/version.cmake against ex-rust's init.rs), "
        "so a fixture dir would only restate its unit tests. "
        "tools/vibeos-lint/src/rules/nt_version_sync.rs drives compare with version.cmake bumped "
        "to 26100 against init.rs at 22631 and an NtBuildLab at 19045 (positives), the agreeing "
        "pair (negative), and an unparseable side on either end (must error, not pass)."
    ),
    "scan_unterminated_c_literal": (
        "a line-local regex over Rust literals, so a fixture dir would only restate its unit "
        "tests. tools/vibeos-lint/src/rules/unterminated_c_literal.rs drives scan with arp's "
        "unterminated _T! formats, an ERR! byte string and a plain str (positives) and "
        '\\0-terminated, c"..", u16-cast and commented-out lines (negatives).'
    ),
    "scan_wide_to_narrow_cast": (
        "a line regex over Rust sources, so a fixture dir would only restate its unit tests. "
        "tools/vibeos-lint/src/rules/wide_to_narrow_cast.rs drives scan with tftpd's "
        "`TEXT!(['A' as u16, ..].as_ptr()) as *const i8` event names, a sealed wide array "
        'and a `*mut u8` cast as positive controls, and b".." strings, *W calls, u16 '
        "pointers and comments as negatives."
    ),
    "scan_struct_step_vs_c": (
        "pairs each Rust function with its same-module C twin and asks whether a byte-pointer "
        "step `(X as *const u8).add(N)` stands where the C steps the struct, `(T *)(X + N)`, "
        "so a fixture dir would only restate its unit tests. "
        "tools/vibeos-lint/src/rules/struct_step_vs_c.rs drives the shape that shipped "
        "(bcrypt import_rsa_key reading the exponent one BYTE past the blob header) as the "
        "positive, and a C twin that steps bytes itself, a byte-pointer parameter, and "
        "nolint as negatives."
    ),
    "scan_strcmp_polarity_vs_c": (
        "pairs each Rust function with its same-module C twin and compares string-compare "
        "polarity per literal, so a fixture dir would only restate its unit tests. "
        "tools/vibeos-lint/src/rules/strcmp_polarity_vs_c.rs drives polarities with tftpd's "
        "inverted netascii/ascii mode test (positive) and its corrected form, truthy C calls "
        "and unclassed uses (assigned, ordered) as negatives."
    ),
    "scan_res_named_types": (
        "reads COMMITTED binary resource objects (git ls-files '*.res'), not Rust source, so "
        "a source fixture dir has nothing to offer it. The parser is driven directly in "
        "tools/vibeos-lint/src/rules/res_named_types.rs with synthetic COFF objects: a "
        "string-typed "
        "MESSAGETABLE fires, the integer type 11 and a genuinely custom string type do not."
    ),
    "scan_res_id_vs_c": (
        "needs the real tree on BOTH sides: a flipped crate's MAKEINTRESOURCE ids and the "
        ".c/.cpp of the C module its CMakeLists.txt names, so a fixture dir would only restate "
        "its unit tests. tools/vibeos-lint/src/rules/res_id_vs_c.rs drives scan with msgina's "
        "IDI_ROSLOGO (dropped from the C: positive), a still-named id, a commented line, a "
        "nolint, a NULL-instance system icon and an unmapped crate (negatives), plus a C file "
        "in a module subdirectory."
    ),
    "scan_ptr_long_narrowed": (
        "a single-line text pattern, fully exercised by the unit test in "
        "tools/vibeos-lint/src/rules/ptr_long_narrowed.rs: desk's "
        "((g as isize) as i32) and a usize->u32 SetClassLongPtrW (positives), an exact "
        "LONG_PTR store, a 32-bit style value, a commented line and a narrowing outside any "
        "*LongPtr call (negatives); a fixture dir would only restate it."
    ),
    "scan_deref_out_address": (
        "a single-line text pattern, fully exercised by the unit test in "
        "tools/vibeos-lint/src/rules/deref_out_address.rs: rshell's ResizeBorderDW "
        "`(*pIDB.GetAddressOf()) as *mut *mut` and a field-path variant (positives), the "
        "correct `x.GetAddressOf()`, a plain read of the slot and a commented line "
        "(negatives); a fixture dir would only restate it."
    ),
    "scan_invented_constants": (
        "needs the real tree on BOTH sides: the self-labelled Rust const and the C module "
        "that crate translates. A synthetic fixture would only prove the regex fires. Its "
        "risky half -- the C expression evaluator -- is unit-tested directly in "
        "tools/vibeos-lint/src/rules/invented_constants.rs, which pins the two bugs "
        "it has actually had "
        "(a name regex matching inside 0x0501, and C's implicit enum numbering after an "
        "explicit initialiser)."
    ),
    "scan_inline_flag_literals": "needs the sdk/include header catalog to know the right value",
    "shell32_tail_inventory": (
        "not a pattern scanner: reconciles the four LIVE CMake source lists against the "
        "ledger in tools/rustconv/data/shell32_cpp_tail.json. Its input is repo state, not "
        "file content, so a fixture tree cannot exercise it — the real ratchet is that every "
        "shell32 TU removal must update the ledger in the same commit or the gate fails."
    ),
}


def _run(ctl: Control, root: Path) -> tuple[int, str]:
    # Ported controls exercise the shipping Rust plugin, including its shared
    # corpus and cross-file collection, rather than a retained Python oracle.
    from tests.qemu.cli import rustlints

    if ctl.name in rustlints.registry(REPO):
        runner = rustlints.ensure(REPO)
        targets = sorted(root.rglob(f"*{ctl.file_suffix}")) if ctl.pass_files else [root]
        assert targets, f"{ctl.name}: fixture produced no {ctl.file_suffix} files"
        fixture_root = (
            root
            if ctl.name
            in {
                "scan_bugcheck_stubs",
                "scan_dropped_seh_pairs",
                "scan_duplicate_symbols",
                "scan_export_shadows",
                "strip_msvc_cmake",
                "vendored_registry",
                "scan_kernel_feature_mode",
                "scan_unsafe_surface",
                "scan_missing_c_twin",
            }
            else REPO
        )
        # scan_unsafe_surface reads its counts file as a git-tracked source.
        if ctl.name in {
            "scan_duplicate_symbols",
            "scan_export_shadows",
            "strip_msvc_cmake",
            "scan_unsafe_surface",
        }:
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            subprocess.run(["git", "-C", str(root), "add", "."], check=True)
        cmd = [str(runner), "--root", str(fixture_root), "--rules", ctl.name]
        for target in targets:
            cmd.extend(["--path", str(target)])
        p = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True)
        result = rustlints.split_output(p, [ctl.name])[ctl.name]
        output = result.stdout + result.stderr
        if fixture_root == root:
            output = "\n".join(f"{root}/{line}" for line in output.splitlines())
        return result.returncode, output
    if ctl.pass_files:
        targets = [str(p) for p in sorted(root.rglob(f"*{ctl.file_suffix}"))]
        assert targets, f"{ctl.name}: fixture produced no {ctl.file_suffix} files"
    else:
        targets = [str(root)]
    if ctl.summary_workspace:
        spec = importlib.util.spec_from_file_location(ctl.name, REPO / ctl.script)
        assert spec is not None and spec.loader is not None
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        out = StringIO()
        with redirect_stdout(out), redirect_stderr(out):
            rc = module.main([*ctl.argv, *targets], summary_root=root)
        return rc, out.getvalue()
    cmd = [sys.executable, str(REPO / ctl.script), *ctl.argv, *targets]
    p = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True)
    return p.returncode, (p.stdout or "") + (p.stderr or "")


def _materialize(tmp_path: Path, files: dict[str, str]) -> Path:
    d = tmp_path / "fixture"
    d.mkdir(parents=True, exist_ok=True)
    for name, content in files.items():
        target = d / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(content)
    return d


def test_irql_fixture_summary_resolves_cross_file_wrapper(tmp_path):
    ctl = next(c for c in CONTROLS if c.name == "scan_irql_balance")
    root = _materialize(
        tmp_path,
        {
            "wrapper.rs": "unsafe fn raise_wrapper() -> u8 {\n"
            "let saved = KeRaiseIrqlToDpcLevel();\nreturn saved;\n}\n",
            "caller.rs": "unsafe fn caller(cond: bool) {\nlet saved = raise_wrapper();\n"
            "if cond { return; }\nKeLowerIrql(saved);\n}\n",
        },
    )
    rc, out = _run(ctl, root)
    assert rc == 0 and "IRQL_LEAK_RETURN" in out and "caller.rs" in out
    (root / "caller.rs").write_text(
        "unsafe fn caller() {\nlet saved = raise_wrapper();\nKeLowerIrql(saved);\nreturn;\n}\n"
    )
    rc, out = _run(ctl, root)
    assert rc == 0 and out == ""


def test_irql_std_path_does_not_inherit_a_workspace_name(tmp_path):
    # Summaries are keyed by bare name: a sleeping workspace `fn read` must not
    # make `core::ptr::read` under a spinlock look like a sleep.
    ctl = next(c for c in CONTROLS if c.name == "scan_irql_balance")
    sleeper = "unsafe fn read() {\nKeWaitForSingleObject(e, 0, 0, 0, t);\n}\n"
    held = (
        "unsafe fn caller(p: *const u32) -> u32 {{\nKeAcquireSpinLock(&mut l, &mut old);\n"
        "let v = {call}(p);\nKeReleaseSpinLock(&mut l, old);\nv\n}}\n"
    )
    root = _materialize(
        tmp_path, {"sleeper.rs": sleeper, "caller.rs": held.format(call="core::ptr::read")}
    )
    rc, out = _run(ctl, root)
    assert rc == 0 and out == "", out
    (root / "caller.rs").write_text(held.format(call="read"))
    rc, out = _run(ctl, root)
    assert rc == 0 and "IRQL_SLEEP_WHILE_HELD" in out, out


def test_irql_cli_default_still_builds_whole_workspace_summaries(tmp_path):
    from tests.qemu.cli import rustlints

    root = _materialize(
        tmp_path,
        {
            "sdk/lib/rust/probe/src/wrapper.rs": (
                "unsafe fn raise_wrapper() -> u8 { "
                "let saved = KeRaiseIrqlToDpcLevel(); return saved; }"
            ),
            "sdk/lib/rust/probe/src/caller.rs": (
                "unsafe fn caller(cond: bool) { let saved = raise_wrapper(); "
                "if cond { return; } KeLowerIrql(saved); }"
            ),
        },
    )
    cp = subprocess.run(
        [str(rustlints.ensure(REPO)), "--root", str(root), "--rules", "scan_irql_balance"],
        capture_output=True,
        text=True,
    )
    assert cp.returncode == 0, cp.stderr
    assert "caller.rs" in cp.stdout and "IRQL_LEAK_RETURN" in cp.stdout


def test_irql_a_passive_only_wait_does_not_make_its_callers_sleep(tmp_path):
    """KeSynchronizeExecution must not propagate its conditional passive wait."""
    ctl = next(c for c in CONTROLS if c.name == "scan_irql_balance")
    root = _materialize(
        tmp_path,
        {
            "ke.rs": "fn KeSynchronizeExecution() { IopSync(); }\n"
            "fn IopSync() { KeWaitForSingleObject(); }\n"
            "fn Caller() { let old = KeRaiseIrqlToDpcLevel(); "
            "KeSynchronizeExecution(); KeLowerIrql(old); }\n"
            "fn BadCaller() { let old = KeRaiseIrqlToDpcLevel(); "
            "IopSync(); KeLowerIrql(old); }\n"
        },
    )
    rc, out = _run(ctl, root)
    assert rc == 0 and "IRQL_SLEEP_WHILE_HELD" in out
    assert "ke.rs:4:" in out and "ke.rs:3:" not in out


@pytest.mark.parametrize(
    "ctl",
    [pytest.param(c, marks=pytest.mark.slow) if c.slow else c for c in CONTROLS],
    ids=lambda c: c.name,
)
def test_positive_control_scanner_is_not_blind(ctl: Control, tmp_path: Path):
    """The scanner MUST flag a shape we know is bad.

    A failure here means the scanner has gone blind — it will report a clean 0
    over a tree that still contains this exact bug.
    """
    root = _materialize(tmp_path, ctl.bad)
    rc, out = _run(ctl, root)
    # The finding must NAME the fixture. An earlier version of this assertion
    # accepted any non-empty output, and lint_kernel duly "passed" on its own
    # banner line ("No unprotected output pointer writes found.") — the harness
    # had the exact disease it exists to detect. Require a located hit.
    hits = [ln for ln in out.splitlines() if str(root) in ln]
    assert hits, (
        f"{ctl.name} did NOT flag its known-bad fixture — the matcher is dead, "
        f"and a clean report from it means nothing.\n"
        f"(exit={rc}; no output line referenced {root})\n--- output ---\n{out}"
    )


@pytest.mark.parametrize(
    "ctl",
    [pytest.param(c, marks=pytest.mark.slow) if c.slow else c for c in CONTROLS],
    ids=lambda c: c.name,
)
def test_negative_control_scanner_is_not_trigger_happy(ctl: Control, tmp_path: Path):
    """The scanner must NOT flag the corrected form of the same code.

    Without this, 'catches the bug' is satisfiable by flagging everything.
    """
    root = _materialize(tmp_path, ctl.good)
    _rc, out = _run(ctl, root)
    findings = [ln for ln in out.splitlines() if str(root) in ln or "fixture/" in ln]
    assert not findings, (
        f"{ctl.name} flagged its known-GOOD fixture — false positive.\n"
        f"--- findings ---\n" + "\n".join(findings)
    )


# One-file rules whose known-bad code is in their own unit tests: (bad, good) here as well.
_ONE_FILE_FAULTS = {
    "scan_asm_memory_order": (
        'fn f() { core::arch::asm!("cli", options(nomem, nostack)); }\n',
        'fn f() { core::arch::asm!("cli", options(nostack)); }\n',
    ),
    "scan_bindgen_padding_index": (
        "unsafe fn f(p: PWND) -> PVOID {\n    (*p).head.__bindgen_padding_0[2] as PVOID\n}\n",
        "unsafe fn f(p: PWND) -> PVOID {\n    (*p).head.pti as PVOID\n}\n",
    ),
    "scan_guard_drop_late": (
        "fn f() {\n    // [guard-drop] MiReleasePfnLock(OldIrql);\n"
        "    ExFreeToNPagedLookasideList(l, e);\n    drop(g);\n}\n",
        "fn f() {\n    // [guard-drop] MiReleasePfnLock(OldIrql);\n"
        "    drop(g);\n    ExFreeToNPagedLookasideList(l, e);\n}\n",
    ),
    "scan_interlocked_plain_store": (
        "fn InterlockedIncrement(p: *mut i32) -> i32 { *p += 1; *p }\n",
        "fn InterlockedIncrement(p: *mut i32) -> i32 "
        "{ (*(p as *const AtomicI32)).fetch_add(1, SeqCst) + 1 }\n",
    ),
    "scan_loop_invariant_cond": (
        "fn f(n: u32) { let mut i = 0u32; while i < n { g(); } }\n",
        "fn f(n: u32) { let mut i = 0u32; while i < n { g(); i += 1; } }\n",
    ),
    "scan_octal_literals": ("fn f() { let mode = 0444; }\n", "fn f() { let mode = 0o444; }\n"),
    "scan_raw_uart_writes": (
        "fn f() { *(Arm64UartKernelBase as *mut u32) = 0x41; }\n",
        "fn f() { Arm64UartPutChar(0x41); }\n",
    ),
    "scan_token_entries": (
        '#[no_mangle] pub unsafe extern "system" fn NtInvented() '
        "{ with_token::<Passive, _>(run); }\n",
        "fn f() {}\n",
    ),
}


def test_a_changed_declaration_is_found_from_both_sides_of_the_store(tmp_path: Path):
    """scan_extern_decl_drift compares files with each other and takes what each one says from
    the lint facts store. With both halves stored, a change to either one must be judged
    against the stored other half."""
    from tests.qemu.cli import rustlints

    runner, rules = rustlints.ensure(REPO), ["scan_extern_decl_drift", "scan_raw_uart_writes"]
    src, store = tmp_path / "tree/sdk/lib/rust/probe-rust/src", tmp_path / "store"
    src.mkdir(parents=True)
    (src.parent / "Cargo.toml").write_text('[package]\nname = "probe-rust"\n')
    # The rule lists the tree's C files with git.
    subprocess.run(["git", "init", "-q", str(tmp_path / "tree")], check=True)

    def findings(depth_here: str, depth_there: str) -> list[str]:
        call = f"pub unsafe fn caller(v: {depth_here} u32) {{ Probe(v); }}\n"
        decl = f'extern "system" {{ fn Probe(V: {depth_here} u32); }}\n'
        (src / "a.rs").write_text(decl + call)
        body = f'pub unsafe extern "system" fn Probe(_V: {depth_there} u32) {{}}\n'
        (src / "b.rs").write_text("#[no_mangle]\n" + body)
        tree = str(tmp_path / "tree")
        cmd = [str(runner), "--root", tree, "--rules", ",".join(rules)]
        env = {**os.environ, "VIBEOS_LINT_FACTS_DIR": str(store)}
        run = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True, env=env)
        got = rustlints.split_output(run, rules)
        assert not any(r.stderr for r in got.values()), run.stderr
        return [ln for ln in got[rules[0]].stdout.splitlines() if "Probe" in ln]

    def records() -> int:
        return sum(1 for f in store.rglob("*.zst") if "extern-decl-drift" in str(f))

    one, two = "*mut", "*mut *mut"
    assert findings(one, one) == []
    assert records(), "nothing reached the store, so this proves nothing"
    assert findings(two, one), "the declaration changed, the definition came from the store"
    assert findings(one, one) == []
    assert findings(one, two), "the definition changed, the declaration came from the store"
    known = records()
    assert findings(one, one) == []
    assert records() == known, "the last run took nothing from the store"


def test_a_fault_in_a_file_the_store_knows_is_found_and_goes_with_its_repair(tmp_path: Path):
    """The findings of a one-file rule come from the lint facts store where the file is the
    same (tools/vibeos-lint/src/file_local.rs). So each of these rules gets its known-bad code
    planted into a file whose clean version is in the store, and then repaired."""
    from tests.qemu.cli import rustlints

    runner = rustlints.ensure(REPO)
    out = subprocess.run([str(runner), "--list-one-file-rules"], capture_output=True, text=True)
    rules = out.stdout.split()
    assert len(rules) > 40, out
    controls = {c.name: (c.bad, c.good) for c in CONTROLS}
    controls |= {n: ({"a.rs": bad}, {"a.rs": good}) for n, (bad, good) in _ONE_FILE_FAULTS.items()}
    assert not set(rules) - set(controls), "a one-file rule without known-bad code"
    root, store = tmp_path / "tree", tmp_path / "store"

    def plant(which: int):
        shutil.rmtree(root, ignore_errors=True)
        for rule in rules:
            for name, text in controls[rule][which].items():
                # scan_token_entries looks nowhere else.
                file = root / "sdk/lib/rust" / rule / name
                file.parent.mkdir(parents=True, exist_ok=True)
                file.write_text(text)

    def findings(**env: str) -> dict[str, list[str]]:
        cmd = [str(runner), "--root", str(root), "--rules", ",".join(rules), "--path", str(root)]
        env = {**os.environ, "VIBEOS_LINT_FACTS_DIR": str(store), **env}
        run = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True, env=env)
        got = rustlints.split_output(run, rules)
        assert not any(r.stderr for r in got.values()), run.stderr
        # Each rule in its own folder; what it says of the others' code is not the point.
        return {r: [ln for ln in got[r].stdout.splitlines() if f"{r}/" in ln] for r in rules}

    plant(1)
    clean = findings()
    assert not any(clean.values()), clean
    records = sum(1 for _ in store.rglob("*.zst"))
    assert records, "nothing reached the store, so this proves nothing"
    assert findings() == clean
    assert sum(1 for _ in store.rglob("*.zst")) == records, "the second run took nothing from it"
    plant(0)
    faults = findings()
    assert [r for r in rules if not faults[r]] == [], "planted, and not found"
    assert faults == findings(VIBEOS_LINT_FACTS_CACHE="0") == findings(VIBEOS_LINT_FACTS_VERIFY="1")
    plant(1)
    assert findings(VIBEOS_LINT_FACTS_VERIFY="1") == clean


def test_every_lint_is_accounted_for():
    """Every gate lint has a control or a written reason it does not.

    This is the property that keeps the harness itself honest: a coverage table
    that silently omits a scanner would be the same failure mode the scanners
    have — looking complete while being blind.
    """
    sys.path.insert(0, str(REPO / "tests" / "qemu"))
    from cli.lints import source_lint_specs

    gate = {name for name, _cmd, _ff in source_lint_specs(REPO)}
    covered = {c.name for c in CONTROLS}
    accounted = covered | set(UNCOVERED)
    missing = sorted(gate - accounted)
    assert not missing, (
        "these gate lints have neither a control nor a documented reason: "
        f"{missing}\nAdd a Control, or add them to UNCOVERED with a reason."
    )


def test_control_names_match_real_lints():
    """Guard against a control that silently tests nothing because the lint was
    renamed — a control pointed at a dead name is itself a liar."""
    sys.path.insert(0, str(REPO / "tests" / "qemu"))
    from cli.lints import source_lint_specs

    gate = {name for name, _cmd, _ff in source_lint_specs(REPO)}
    stale = sorted({c.name for c in CONTROLS} - gate) + sorted(set(UNCOVERED) - gate)
    assert not stale, f"control/UNCOVERED entries name lints that no longer exist: {stale}"


# ── scan_orphan_modules: the ROOTLESS class needs its own control ────────────
# The table's positive control only requires SOME output line naming the fixture, so
# folding a rootless file into the existing orphan fixture would have been satisfied by
# the already-passing orphan hit — the harness would have "covered" the new class while
# proving nothing about it. Hence a targeted pair.
_ROOTLESS_WORKSPACE_CARGO = """\
[workspace]
members = ["real-rust"]
"""
_ROOTLESS_REAL_CARGO = """\
[package]
name = "real-rust"
version = "0.0.0"
edition = "2021"
"""
_ROOTLESS_DUMP = """\
// mscms-rust's exact shape: a translation dumped under sdk/lib/rust/<name>/src with no
// Cargo.toml of its own. `crate_root_of` walks up to the WORKSPACE manifest, whose
// crate_live_files() is empty, and the "unparseable crate -> fail open" branch then
// swallowed the whole directory. 4,782 lines reported clean for as long as the gate existed.
pub fn never_compiled() -> u32 { 7 }
"""
_ROOTLESS_DUMP_BANNERED = "//! ORPHAN-BY-DESIGN: parked, unintegrated.\n" + _ROOTLESS_DUMP


def _orphan_out(tmp_path: Path, files: dict) -> tuple[Path, str]:
    root = _materialize(tmp_path, files)
    ctl = next(c for c in CONTROLS if c.name == "scan_orphan_modules")
    _rc, out = _run(ctl, root)
    return root, out


def test_rootless_crate_is_not_invisible(tmp_path: Path):
    """A directory of .rs with NO crate root above it must be reported, not failed open."""
    root, out = _orphan_out(
        tmp_path,
        {
            "Cargo.toml": _ROOTLESS_WORKSPACE_CARGO,
            "real-rust/Cargo.toml": _ROOTLESS_REAL_CARGO,
            "real-rust/src/lib.rs": "pub fn ok() -> u32 { 1 }\n",
            "dump-rust/src/dumped.rs": _ROOTLESS_DUMP,
        },
    )
    hits = [ln for ln in out.splitlines() if "[ROOTLESS]" in ln and "dumped.rs" in ln]
    assert hits, f"rootless dump was not reported.\n(root={root})\n--- output ---\n{out}"
    # ...and the real crate beside it must NOT be swept up by the same rule. Match on the
    # crate's PATH, not on "lib.rs" — the finding's own text says "no crate root
    # (lib.rs/main.rs) above this file", so a substring test hits the message, not a hit.
    assert not [ln for ln in out.splitlines() if "real-rust" in ln], out


def test_rootless_crate_accepts_the_same_banner_escape(tmp_path: Path):
    """Declaring it is the sanctioned move — the gate is 'no UNDECLARED orphans'."""
    _root, out = _orphan_out(
        tmp_path,
        {
            "Cargo.toml": _ROOTLESS_WORKSPACE_CARGO,
            "real-rust/Cargo.toml": _ROOTLESS_REAL_CARGO,
            "real-rust/src/lib.rs": "pub fn ok() -> u32 { 1 }\n",
            "dump-rust/src/dumped.rs": _ROOTLESS_DUMP_BANNERED,
        },
    )
    assert "[ROOTLESS]" not in out, out


def test_bugcheck_stubs_skips_a_nested_git_checkout(tmp_path: Path):
    """The scanner globs `**/rust_cohab_stub.c`, so without pruning it reads any
    worktree nested under the repo (agents create them at
    `.claude/worktrees/<lane>`) and reports that lane's stubs, at that lane's
    commit, as findings here.

    Real incident 2026-07-26: a `.claude/worktrees/fex-m4` checkout added 18
    phantom fastfat findings to an unrelated lane's `check`, failing the gate on
    all three arches with duplicates of already-baselined findings. That is the
    READ side of the fleet-isolation law -- a verdict that depends on which
    nested checkouts happen to exist on this machine is not a gate.
    """
    root = _materialize(
        tmp_path,
        {
            "drivers/foo/rust_cohab_stub.c": _STUBS_BAD_C,
            "drivers/foo/foo.h": _STUBS_HEADER,
            "sdk/lib/rust/foo-rust/src/lib.rs": _STUBS_BAD_RS,
        },
    )
    from tests.qemu.cli import rustlints

    cmd = [str(rustlints.ensure(REPO)), "--root", str(root), "--rules", "scan_bugcheck_stubs"]
    before = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True).stdout
    assert before.strip(), "fixture must produce findings, else this proves nothing"

    # Same content again, but inside a nested checkout: must add NOTHING.
    nested = root / ".claude" / "worktrees" / "sibling"
    for rel in (
        "drivers/foo/rust_cohab_stub.c",
        "drivers/foo/foo.h",
        "sdk/lib/rust/foo-rust/src/lib.rs",
    ):
        dst = nested / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        dst.write_text((root / rel).read_text())
    (nested / ".git").write_text("gitdir: /elsewhere/.git/worktrees/sibling\n")

    after = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True).stdout
    assert after == before, f"nested checkout leaked findings:\n{after}"
    assert ".claude" not in after


# --- scan_extern_decl_drift: a re-export is not an alias of itself -----------


def test_decl_drift_sees_through_a_c_void_re_export(tmp_path: Path):
    """`pub type c_void = core::ffi::c_void;` must not read as the cycle `c_void -> c_void`.

    This one cannot be caught by the negative control, because its failure mode
    is SILENCE: a cycle resolves to "undecidable", the tool skips the parameter,
    and the report is clean for the wrong reason. It cost real coverage — every
    type spelled through PVOID, which in this tree is most of them.

    So assert the finding is actually PRODUCED. The drift below is only visible
    if `*mut c_void` resolves: decl `*mut PVOID` is two levels, def `PVOID` is
    one, and PVOID is `*mut c_void`.
    """
    root = _materialize(
        tmp_path,
        {
            "probe-rust/Cargo.toml": '[package]\nname = "probe-rust"\n',
            "probe-rust/src/a.rs": (
                "pub type c_void = core::ffi::c_void;\n"
                "pub type PVOID = *mut c_void;\n"
                'extern "system" {\n'
                "    fn ExFreePool(P: *mut PVOID);\n"
                "}\n"
                "pub unsafe fn caller(p: *mut PVOID) { ExFreePool(p); }\n"
            ),
            "probe-rust/src/b.rs": (
                "pub type PVOID = *mut core::ffi::c_void;\n"
                "#[no_mangle]\n"
                'pub unsafe extern "system" fn ExFreePool(_P: PVOID) {}\n'
            ),
        },
    )
    from tests.qemu.cli import rustlints

    cmd = [
        str(rustlints.ensure(REPO)),
        "--root",
        str(REPO),
        "--rules",
        "scan_extern_decl_drift",
        "--path",
        str(root),
    ]
    out = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True).stdout
    assert "ExFreePool" in out, (
        "the c_void re-export made PVOID undecidable — coverage lost silently\n" + out
    )


# ── scan_orphan_modules: the PHANTOM class (a `mod` with no file behind it) ──
# Its own control for the same reason ROOTLESS needed one: the table's positive control is
# satisfied by ANY output line naming the fixture, so folding a phantom into the orphan
# fixture would be "covered" by the already-passing orphan hit and prove nothing.
#
# The class comes from desk (2026-08-05): lib.rs carried `pub mod guid;` against a file that
# never existed, and separately declared 20 TUs when 17 had been translated. Both survived a
# full green `check` AND `check-tooling`, because a crate parked out of `workspace.members`
# is never compiled and no source scanner opens a path that is absent.
_PHANTOM_CARGO = """\
[package]
name = "phantom-fixture"
version = "0.0.0"
edition = "2021"
"""
_PHANTOM_BAD_LIB = """\
pub mod real;
pub mod ghost;
"""
_PHANTOM_GOOD_LIB = """\
pub mod real;
// A `#[path]` selector names its own file and must NOT read as a phantom — this is the
// per-arch island shape (`types_i386.rs`) every translated crate carries.
#[cfg_attr(target_arch = "x86", path = "real.rs")]
pub mod selected;
// A directory module resolves through `<name>/mod.rs`, not `<name>.rs`.
pub mod dir_mod;
"""


def test_phantom_module_is_reported(tmp_path: Path):
    """`mod ghost;` with no ghost.rs cannot compile — and nothing else can see it."""
    _root, out = _orphan_out(
        tmp_path,
        {
            "Cargo.toml": _PHANTOM_CARGO,
            "src/lib.rs": _PHANTOM_BAD_LIB,
            "src/real.rs": "pub fn ok() -> u32 { 1 }\n",
        },
    )
    hits = [ln for ln in out.splitlines() if "[PHANTOM]" in ln and "ghost" in ln]
    assert hits, f"phantom `mod ghost;` was not reported.\n--- output ---\n{out}"


def test_path_attr_and_dir_modules_are_not_phantoms(tmp_path: Path):
    """The must-NOT-fire half. A gate that flags every per-arch `#[path]` island would fire
    on essentially every translated crate in the tree and be turned off within the hour."""
    _root, out = _orphan_out(
        tmp_path,
        {
            "Cargo.toml": _PHANTOM_CARGO,
            "src/lib.rs": _PHANTOM_GOOD_LIB,
            "src/real.rs": "pub fn ok() -> u32 { 1 }\n",
            "src/dir_mod/mod.rs": "pub fn ok() -> u32 { 2 }\n",
        },
    )
    assert "[PHANTOM]" not in out, f"false positive on a legitimate module shape:\n{out}"


def test_type_alias_tchar_family_is_compared_within_a_crate_only(tmp_path):
    """BCHAR is WCHAR in a -DUNICODE module's island and BYTE in an ANSI one's (the
    appcompat shims): two right answers to two compiles, not a contradiction. Inside ONE
    crate the two widths are still a bug (aclui's TCHAR once came from the ANSI glob)."""
    rust = tmp_path / "sdk" / "lib" / "rust"
    for crate, rhs in (("wide-rust", "WCHAR"), ("ansi-rust", "BYTE")):
        (rust / crate / "src").mkdir(parents=True)
        (rust / crate / "src" / "types.rs").write_text(
            f"pub type WCHAR = u16;\npub type BYTE = u8;\npub type BCHAR = {rhs};\n"
        )
    ctl = Control(
        name="scan_type_alias_contradictions", script="tools/scan_type_alias_contradictions.py"
    )
    _rc, output = _run(ctl, tmp_path)
    assert not [line for line in output.splitlines() if ": BCHAR = " in line]
    (rust / "wide-rust" / "src" / "prelude.rs").write_text("pub type BCHAR = u8;\n")
    _rc, output = _run(ctl, tmp_path)
    hits = [line for line in output.splitlines() if ": BCHAR = " in line]
    assert hits and all("wide-rust" in line for line in hits)


def test_inline_flag_literal_is_paired_within_its_own_field(tmp_path):
    """c_data_port's keyboard tables: `VSC_VK { Vsc: 0x10 as BYTE, Vk: 433 as USHORT
    /* VK_MEDIA_PREV_TRACK | KBDEXT */ }`. The comment annotates 433 alone (0xB1 | 0x100);
    pairing the scan code 0x10 with the VK, and an |-list whose KBDEXT the catalog does not
    know, were 4108 false findings."""
    from tests.qemu.cli import rustlints

    rust = tmp_path / "sdk/lib/rust"
    rust.mkdir(parents=True)
    headers = tmp_path / "sdk/include/xdk"
    headers.mkdir(parents=True)
    (headers / "fixture.h").write_text("#define VK_MEDIA_PREV_TRACK 0xB1\n#define VK_HOME 0x24\n")
    rs = rust / "t.rs"
    rs.write_text(
        "static T: [VSC_VK; 2] = [\n"
        "    VSC_VK { Vsc: 0x10 as BYTE, Vk: 433 as USHORT /* VK_MEDIA_PREV_TRACK | KBDEXT */ },\n"
        "    VSC_VK { Vsc: 0x47 as BYTE, Vk: 3108 as USHORT /* VK_HOME | KNUMS */ },\n"
        "];\n"
        "const BAD: u32 = 0x25; // VK_HOME\n"
    )
    cp = subprocess.run(
        [
            str(rustlints.ensure(REPO)),
            "--root",
            str(tmp_path),
            "--rules",
            "scan_inline_flag_literals",
        ],
        capture_output=True,
        text=True,
    )
    result = rustlints.split_output(cp, ["scan_inline_flag_literals"])["scan_inline_flag_literals"]
    assert result.stdout.splitlines() == [
        "sdk/lib/rust/t.rs:5: literal 0x25 tagged /* VK_HOME */ but VK_HOME = 0x24 (36)"
    ]


def test_formatless_printf_name_needs_a_real_printf(tmp_path):
    """apphelp's `SeiPrintFunctionName(lpProcName, szOrdProcFmt)` ends in a `...Fmt`
    parameter and its name contains Print+F(unctionName); it is not a printf, and the old
    case-insensitive `printf` match flagged it. A real one must still flag."""
    rs = tmp_path / "x.rs"
    rs.write_text(
        "#[no_mangle]\n"
        'pub unsafe extern "C" fn SeiPrintFunctionName(p: LPCSTR, szOrdProcFmt: *mut i8)'
        " -> LPCSTR { p }\n"
        "#[no_mangle]\n"
        'pub unsafe extern "C" fn DbgPrintfEx(Format: PCSTR) -> u32 { 0 }\n'
    )
    rc, output = _run(
        Control(name="scan_formatless_printf", script="tools/scan_formatless_printf.py"),
        tmp_path,
    )
    assert rc == 0, output
    assert [
        line.rsplit(" ", 1)[-1] for line in output.splitlines() if "formatless-printf" in line
    ] == ["DbgPrintfEx"]
