//! `CFolder.cpp`'s free half — one `extern "C"` factory, the TU's only non-method function.
//!
//! Split from the class module for the usual reason (`--cpp-com --class` and
//! `--free-functions` are separate runs and each overwrites its own file wholesale), but this
//! one is HAND-WRITTEN rather than generated: `--free-functions` on this TU fails in the
//! PREAMBLE step, twice in a row, with `empty output (finish_reason=stop)` — the reasoning
//! budget goes on the file-scope closure and never reaches the body. Paying that repeatedly
//! to translate a three-line forwarder is waste, and the forwarder is short enough to
//! transcribe against the C with nothing left to interpret.
//!
//! If this TU ever grows a second free function, translate it properly rather than extending
//! this file by hand.

use crate::prelude::*;
use crate::shell32::CFolder::{CFolder_CreateInstance, IID_IDispatch};
use crate::shell_dispatch::CShellDispatch_Constructor;

/// `extern "C" HRESULT WINAPI CFolder_CreateFromPidl(LPCITEMIDLIST pidl, REFIID riid,
/// void **ppv)` — CFolder.cpp:12. The whole body is
/// `return ShellObjectCreatorInit<CFolder>(const_cast<LPITEMIDLIST>(pidl), riid, ppv);`.
///
/// `const_cast` is a compile-time-only change of qualification with no ABI effect, and
/// `ShellObjectCreatorInit<CFolder>` is the internal activation the deterministic layer
/// lowers to `CFolder_CreateInstance`, so the forward is the whole translation.
///
/// `WINAPI` is stdcall on i386 and the platform default elsewhere, which is exactly what
/// `extern "system"` spells. The casts cross the nominal split between the prelude's
/// island types and the ones `CFolder.rs` renders locally from the header — same layout,
/// distinct Rust types.
///
/// Upstream c891aefdcff gave `CFolder::Initialize` a second argument, the Application
/// IDispatch, and stopped creating a CShellDispatch per folder; the one-argument
/// `ShellObjectCreatorInit` above no longer compiles against it. The Rust callers
/// (CShellDispatch::NameSpace / BrowseForFolder) now pass their own object through
/// `CFolder_CreateInstance`, and this export keeps its old contract for anything that still
/// names it: the folder gets a fresh CShellDispatch as its Application, as before the change.
#[no_mangle]
pub unsafe extern "system" fn CFolder_CreateFromPidl(
    pidl: LPCITEMIDLIST,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut pApp: *mut IUnknown = core::ptr::null_mut();
    let hr = CShellDispatch_Constructor(
        core::ptr::addr_of!(IID_IDispatch).cast(),
        core::ptr::addr_of_mut!(pApp).cast(),
    );
    if hr < 0 {
        return hr;
    }
    let hr = CFolder_CreateInstance(pidl, pApp.cast(), riid.cast(), ppv);
    ((*(*pApp).lpVtbl).Release)(pApp);
    hr
}
