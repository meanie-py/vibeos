//! sdk/lib/conutils/conutils_variadic_shims.c as Rust on STABLE (1.92): the six `...` console
//! entry points as varargs-rust `va_entry!` thunks. Stable Rust cannot define a C-variadic
//! function (c_variadic is stable from 1.100: swap these for `args: ...` definitions then,
//! rust-1.100-bump-plan.md §3c). The thunk lays the argument list out contiguously, so fixed
//! argument i is `a.get(i)` and `a.va(n)` is the `va_list` after n fixed ones, exactly the
//! pointer the C's `va_start` produced. (From 2026-12-20 to 12-21 these were hand-written
//! per-arch trampolines duplicating va_entry!; graded by tools/payloads/conva and
//! tools/payloads/vashape.)
//!
//! The three Msg variants clear FORMAT_MESSAGE_ARGUMENT_ARRAY and pass a POINTER to the
//! `va_list`, as the C does: the arguments are a va_list, never an array.

use ntdll_sys::nt::*;
use varargs_rust::va_entry;

use crate::conutils::outstream::{
    ConMsgPrintfV, ConPrintfV, ConResMsgPrintfExV, ConResMsgPrintfV, ConResPrintfExV,
    ConResPrintfV,
};

const FORMAT_MESSAGE_ARGUMENT_ARRAY: u32 = 0x0000_2000;

// INT ConPrintf(PCON_STREAM Stream, PCWSTR szStr, ...)
va_entry!(ConPrintf => |a| -> i32 { ConPrintfV(a.get(0) as _, a.get(1) as _, a.va(2) as va_list) });
// INT ConResPrintf(PCON_STREAM Stream, UINT uID, ...)
va_entry!(ConResPrintf => |a| -> i32 { ConResPrintfV(a.get(0) as _, a.get(1) as _, a.va(2) as va_list) });
// INT ConResPrintfEx(PCON_STREAM Stream, HINSTANCE hInstance, UINT uID, LANGID LanguageId, ...)
va_entry!(ConResPrintfEx => |a| -> i32 {
    ConResPrintfExV(a.get(0) as _, a.get(1) as _, a.get(2) as _, a.get(3) as _, a.va(4) as va_list)
});
// INT ConMsgPrintf(PCON_STREAM Stream, DWORD dwFlags, LPCVOID lpSource, DWORD dwMessageId,
//                  DWORD dwLanguageId, ...)
va_entry!(ConMsgPrintf => |a| -> i32 {
    let mut va = a.va(5) as va_list;
    ConMsgPrintfV(a.get(0) as _, a.get(1) as u32 & !FORMAT_MESSAGE_ARGUMENT_ARRAY, a.get(2) as _,
                  a.get(3) as _, a.get(4) as _, &mut va)
});
// INT ConResMsgPrintf(PCON_STREAM Stream, DWORD dwFlags, UINT uID, ...)
va_entry!(ConResMsgPrintf => |a| -> i32 {
    let mut va = a.va(3) as va_list;
    ConResMsgPrintfV(a.get(0) as _, a.get(1) as u32 & !FORMAT_MESSAGE_ARGUMENT_ARRAY, a.get(2) as _, &mut va)
});
// INT ConResMsgPrintfEx(PCON_STREAM Stream, HINSTANCE hInstance, DWORD dwFlags, UINT uID,
//                       LANGID LanguageId, ...)
va_entry!(ConResMsgPrintfEx => |a| -> i32 {
    let mut va = a.va(5) as va_list;
    ConResMsgPrintfExV(a.get(0) as _, a.get(1) as _, a.get(2) as u32 & !FORMAT_MESSAGE_ARGUMENT_ARRAY,
                       a.get(3) as _, a.get(4) as _, &mut va)
});
