use crate::prelude::*;
// uuid.c's IID_IMIL* DEFINE_GUIDs are also in guid.c: initguid storage is DECLSPEC_SELECTANY in
// C, so the duplicates merge at link; a #[no_mangle] static does not, so guid.rs owns them.
#[allow(unused_imports)]
pub use crate::windowscodecs::guid::{
    IID_IMILBitmap, IID_IMILBitmapLock, IID_IMILBitmapScaler, IID_IMILBitmapSource,
    IID_IMILFormatConverter, IID_IMILPalette,
};
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
