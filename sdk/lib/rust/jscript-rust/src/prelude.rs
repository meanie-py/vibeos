//! jscript-rust prelude — the single import surface the translated modules use.
//! Bridges the bindgen `types` island and the translated C. Anything bindgen leaves out
//! (CRT, inlines, sibling-C externs, hand-transcribed consts) is declared here ONCE.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use crate::types::*;
pub use core::ffi::{c_char, c_int, c_long, c_short, c_uchar, c_uint, c_ushort, c_void};
// C's `size_t`: bindgen spells it `usize` inline, so no island carries the name the C uses.
pub type size_t = usize;
// <stdint.h>/<stddef.h> names: no island allowlists those headers (ddraw used 26 of them).
// Fixed-width, so identical on every target; an island that does carry one shadows nothing
// (a glob import never conflicts with an item the prelude defines).
pub type int8_t = i8;
pub type int16_t = i16;
pub type int32_t = i32;
pub type int64_t = i64;
pub type uint8_t = u8;
pub type uint16_t = u16;
pub type uint32_t = u32;
pub type uint64_t = u64;
pub type intptr_t = isize;
pub type uintptr_t = usize;
pub type ptrdiff_t = isize;
pub use core::ptr::{addr_of, addr_of_mut};

// ================= debug ======================================================================
// The wine/debug.h channel (TRACE/ERR/WARN/FIXME): wine's own flag test on the default
// channel, then ros_dbg_log -- win32macros-rust's WINE_*! macros, which expand HERE (the
// channel storage and the ros_dbg_log extern are this crate's; `port resolve` writes them).
// MACROS, never out-of-line fns: an out-of-line wrapper is an optimization barrier that
// uncloaks latent ABI mismatches into ud2 (field manual §9.65).
#[macro_export] macro_rules! TRACE { ($($arg:tt)*) => { win32macros_rust::WINE_TRACE!($($arg)*) }; }
#[macro_export] macro_rules! ERR   { ($($arg:tt)*) => { win32macros_rust::WINE_ERR!($($arg)*) }; }
#[macro_export] macro_rules! WARN  { ($($arg:tt)*) => { win32macros_rust::WINE_WARN!($($arg)*) }; }
#[macro_export] macro_rules! FIXME { ($($arg:tt)*) => { win32macros_rust::WINE_FIXME!($($arg)*) }; }
pub use crate::{ERR, FIXME, TRACE, WARN};
// A Wine module's ReactOS-only TUs use reactos/debug.h too (crypt32's unixlib.c:
// `UNIMPLEMENTED;`), so the Wine prelude carries the ReactOS no-ops as well.
// reactos/debug.h DPRINT/UNIMPLEMENTED — MACROS, never out-of-line fns
// (field manual §9.65: an out-of-line no-op is an optimization barrier). debug_macros.py
// rewrites C's bare `UNIMPLEMENTED;` to `UNIMPLEMENTED!()`, so the prelude must have it.
// DPRINT1 and UNIMPLEMENTED PRINT in this DBG=1 tree, kernel and user mode alike: it comes from
// win32macros-rust with the other macros. DPRINT is off, but its arguments still
// type-check (DBG_TYPECHECK: a never-called closure), so a stale one is a compile error
// rather than silently swallowed tokens.
#[macro_export] macro_rules! DPRINT {
    ($($arg:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($arg)*) };
}
#[macro_export] macro_rules! UNIMPLEMENTED { () => { ::win32macros_rust::WINE_UNIMPLEMENTED!() }; }
#[macro_export] macro_rules! UNIMPLEMENTED_ONCE { () => {{ static __WARNED: ::core::sync::atomic::AtomicBool = ::core::sync::atomic::AtomicBool::new(false); if !__WARNED.swap(true, ::core::sync::atomic::Ordering::Relaxed) { $crate::UNIMPLEMENTED!() } }}; }
pub use crate::{DPRINT, UNIMPLEMENTED, UNIMPLEMENTED_ONCE};

// ================= CRT ========================================================================
// NEVER hand-write memcpy/memset/memmove/memcmp in Rust: LLVM folds any byte-copy loop back into
// a call to the function itself → infinite self-recursion → silent hang. Import them (AGENTS.md).
extern "C" {
    pub fn memcpy(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memset(dest: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    pub fn memmove(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    pub fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
}

// bindgen does not emit NULL (a macro) nor NT_SUCCESS (an inline).
pub const NULL: *mut c_void = core::ptr::null_mut();
#[inline(always)]
pub fn NT_SUCCESS(s: NTSTATUS) -> bool {
    s >= 0
}
// Translations reach for the C MACRO forms too (`NT_SUCCESS!(st)`, `CONTAINING_RECORD!(p, T, f)`)
// and a fresh crate otherwise starts with `cannot find macro` in every module that walks a list.
// Address arithmetic, so neither needs an `unsafe` context of its own.
#[macro_export] macro_rules! NT_SUCCESS { ($s:expr) => { (($s) as i32) >= 0 }; }
#[macro_export] macro_rules! CONTAINING_RECORD {
    // An indexed member (`Tail.Overlay.DriverContext[0]`): offsetof the array plus the
    // element stride, as clang folds it -- offset_of! refuses an index.
    ($addr:expr, $ty:ty, $($field:ident).+ [ $idx:expr ] $(,)?) => {{
        const fn __elem<T, const N: usize>(_: *const [T; N]) -> usize {
            core::mem::size_of::<T>()
        }
        let slot = core::mem::MaybeUninit::<$ty>::uninit();
        let stride = __elem(unsafe { core::ptr::addr_of!((*slot.as_ptr()).$($field).+) });
        (($addr) as usize - (core::mem::offset_of!($ty, $($field).+) + ($idx) as usize * stride))
            as *mut $ty
    }};
    // C's field argument is a member PATH (`Tail.Overlay.ListEntry`), and the model
    // often leaves a trailing comma after a multi-line call.
    ($addr:expr, $ty:ty, $($field:ident).+ $(,)?) => {
        (($addr) as usize - core::mem::offset_of!($ty, $($field).+)) as *mut $ty
    };
}
pub use crate::{CONTAINING_RECORD, NT_SUCCESS};
// The Win32 header macros, ported once in win32macros-rust, not per module.
pub use win32macros_rust::{ALIGN_UP, ARRAYSIZE, ARRAY_SIZE, ASSERT, C_ASSERT, CopyMemory, DBG_TYPECHECK, DBG_UNREFERENCED_LOCAL_VARIABLE, DPRINT1, DWLP_DLGPROC, DWLP_MSGRESULT, DWLP_USER, ERR_ON, FAILED_UNEXPECTEDLY, FD_SET, FD_ZERO, FIELD_OFFSET, FIXME_ON, GET_WHEEL_DELTA_WPARAM, GET_X_LPARAM, GET_Y_LPARAM, GetAValue, GetBValue, GetGValue, GetRValue, HIBYTE, HIWORD, HRESULT_FROM_WIN32, HandleToUlong, IDE_SET_ADVANCE_PIO_MODE, IDE_SET_DEFAULT_PIO_MODE, IDE_SET_MWDMA_MODE, IDE_SET_SWDMA_MODE, IDE_SET_UDMA_MODE, INVALID_HANDLE_VALUE, IS_INTRESOURCE, InitializeObjectAttributes, IntToPtr, InterlockedCompareExchange, InterlockedCompareExchangePointer, InterlockedDecrement, InterlockedDecrement64, InterlockedExchange, InterlockedExchangePointer, InterlockedIncrement, InterlockedIncrement64, IsContainerPartition, IsEqualGUID, IsFTPartition, IsRecognizedPartition, LANGIDFROMLCID, LOBYTE, LOWORD, LongToHandle, LongToPtr, MAKEINTATOM, MAKEINTRESOURCEA, MAKEINTRESOURCEW, MAKELANGID, MAKELCID, MAKELONG, MAKEWORD, MoveMemory, PAGE_ROUND_UP, PRIMARYLANGID, PtrToInt, PtrToLong, PtrToUint, PtrToUlong, RGB, RGBA, RTL_CONSTANT_STRING, RTL_CONTAINS_FIELD, RTL_FIELD_SIZE, RTL_NUMBER_OF, RTL_NUMBER_OF_FIELD, RTL_SIZEOF_THROUGH_FIELD, RtlCopyMemory, RtlFillMemory, RtlGetProcessHeap, RtlMoveMemory, RtlSecureZeroMemory, RtlZeroMemory, SORTIDFROMLCID, SRB_STATUS, SUBLANGID, SecureZeroMemory, TRACE_ON, UIntToPtr, ULongToHandle, ULongToPtr, UNICODE_NULL, UNIMPLEMENTED_DBGBREAK, UNREACHABLE, UNREFERENCED_PARAMETER, UintToPtr, UlongToHandle, UlongToPtr, WARN_ON, WINE_ERR, WINE_ERR_, WINE_FIXME, WINE_FIXME_, WINE_TRACE, WINE_TRACE_, WINE_WARN, WINE_WARN_, ZeroMemory, __HRESULT_FROM_WIN32, __debugbreak, __p___argc, __p___argv, __p___wargv, __p__environ, __p__pgmptr, __p__wenviron, __p__wpgmptr, __wine_dprintf, __wine_is_debug_on, _byteswap_uint64, _byteswap_ulong, _byteswap_ushort, _countof, debugstr_a, debugstr_an, debugstr_fourcc, debugstr_guid, debugstr_variant, debugstr_vt, debugstr_w, debugstr_wn, heap_alloc, heap_alloc_zero, heap_calloc, heap_free, heap_realloc, iswalnum, iswalpha, iswcntrl, iswdigit, iswgraph, iswlower, iswprint, iswpunct, iswspace, iswupper, iswxdigit, lrintf, strlenW, tolowerW, wide_bytes, wine_dbgstr_a, wine_dbgstr_fourcc, wine_dbgstr_guid, wine_dbgstr_longlong, wine_dbgstr_rect, wine_dbgstr_variant, wine_dbgstr_vt, wine_dbgstr_w};

// The island re-exports the base NT identity: pub use ntdll_sys::nt::*;

// activscp.h's interfaces by pointer width: `#ifdef _WIN64 #define IActiveScriptParse
// IActiveScriptParse64 #else ...32`. A macro alias, so bindgen emits only the 32/64 structs and
// `port resolve` asks for these by hand (owed: resolve should emit _WIN64 type aliases itself).
#[cfg(target_pointer_width = "64")]
pub type IActiveScriptParse = IActiveScriptParse64;
#[cfg(target_pointer_width = "32")]
pub type IActiveScriptParse = IActiveScriptParse32;
#[cfg(target_pointer_width = "64")]
pub type IActiveScriptParseProcedure2 = IActiveScriptParseProcedure2_64;
#[cfg(target_pointer_width = "32")]
pub type IActiveScriptParseProcedure2 = IActiveScriptParseProcedure2_32;
// ... and the IIDs the same way (`#define IID_IActiveScriptParse IID_IActiveScriptParse64`).
// jscript.rs named the 64-bit IIDs unconditionally, so every i386 QueryInterface for
// IActiveScriptParse returned E_NOINTERFACE and the winetests crashed on the NULL interface.
#[cfg(target_pointer_width = "64")]
pub use crate::types::IID_IActiveScriptParse64 as IID_IActiveScriptParse;
#[cfg(target_pointer_width = "32")]
pub use crate::types::IID_IActiveScriptParse32 as IID_IActiveScriptParse;
#[cfg(target_pointer_width = "64")]
pub use crate::types::IID_IActiveScriptParseProcedure64 as IID_IActiveScriptParseProcedure;
#[cfg(target_pointer_width = "32")]
pub use crate::types::IID_IActiveScriptParseProcedure32 as IID_IActiveScriptParseProcedure;
#[cfg(target_pointer_width = "64")]
pub use crate::types::IID_IActiveScriptParseProcedure2_64 as IID_IActiveScriptParseProcedure2;
#[cfg(target_pointer_width = "32")]
pub use crate::types::IID_IActiveScriptParseProcedure2_32 as IID_IActiveScriptParseProcedure2;

// ==== jscript-rust hand additions (hand-written; NOT generated, `rustconv` never rewrites this block) ====
// C type names the translated bodies spell in parameter lists (`unsigned argc`, `double d`).
pub type unsigned = c_uint;
pub type double = f64;
// sdk/include/psdk/minwindef.h:75,79. The island spells these u32, but C BOOL is int (BOOL is c_int here).
pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;
// <math.h>: jscript uses the double forms of NAN and INFINITY.
pub const INFINITY: f64 = f64::INFINITY;
pub const NAN: f64 = f64::NAN;
// jsdisp.idl:33  `const unsigned int PROPF_METHOD = 0x0100;` (the IDL is the only definition of it).
pub const PROPF_METHOD: u32 = 0x0100;
// sdk/include/psdk/guiddef.h:98 `#define IID_NULL GUID_NULL`; ks.h:106 GUID_NULL is the all-zero GUID.
pub const GUID_NULL: GUID = GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] };
pub static IID_NULL: GUID = GUID_NULL;
// wchar.h's wmemchr is a header inline, not an msvcrt export (win32macros-rust says why).
pub use win32macros_rust::wmemchr;
// dll/win32/jscript/jsval.h:81-97. The layout guard is `__i386__` (JSVAL_DOUBLE_LAYOUT_PTR32), so the
// 32-bit variant reads `.u.s.<field>` and the 64-bit variant reads the flat `.type_` / `.u.<field>`.
// Each expands to a raw PLACE pointer, because the translated call sites write `*__JSVAL_X(p) = v`.
#[cfg(target_pointer_width = "32")]
#[macro_export]
macro_rules! __JSVAL_TYPE { ($x:expr) => { ($x).u.s.tag }; }
#[cfg(target_pointer_width = "32")]
#[macro_export]
macro_rules! __JSVAL_BOOL { ($x:expr) => { ($x).u.s.u.b }; }
#[cfg(target_pointer_width = "32")]
#[macro_export]
macro_rules! __JSVAL_STR { ($x:expr) => { ($x).u.s.u.str_ }; }
#[cfg(target_pointer_width = "32")]
#[macro_export]
macro_rules! __JSVAL_OBJ { ($x:expr) => { ($x).u.s.u.obj }; }
#[cfg(target_pointer_width = "32")]
#[macro_export]
macro_rules! __JSVAL_VAR { ($x:expr) => { ($x).u.s.u.v }; }
#[cfg(target_pointer_width = "64")]
#[macro_export]
macro_rules! __JSVAL_TYPE { ($x:expr) => { ($x).type_ }; }
#[cfg(target_pointer_width = "64")]
#[macro_export]
macro_rules! __JSVAL_BOOL { ($x:expr) => { ($x).u.b }; }
#[cfg(target_pointer_width = "64")]
#[macro_export]
macro_rules! __JSVAL_STR { ($x:expr) => { ($x).u.str_ }; }
#[cfg(target_pointer_width = "64")]
#[macro_export]
macro_rules! __JSVAL_OBJ { ($x:expr) => { ($x).u.obj }; }
#[cfg(target_pointer_width = "64")]
#[macro_export]
macro_rules! __JSVAL_VAR { ($x:expr) => { ($x).u.v }; }
pub use crate::{__JSVAL_BOOL, __JSVAL_OBJ, __JSVAL_STR, __JSVAL_TYPE, __JSVAL_VAR};
// sdk/include/wine/rbtree.h:26 RB_ENTRY_VALUE / :414 WINE_RB_ENTRY_VALUE: the container of an embedded
// rb_entry (container_of, via offset_of!). Wrapping, because the iteration macros compare the cursor
// against RB_ENTRY_VALUE(0, ..).
#[macro_export]
macro_rules! RB_ENTRY_VALUE {
    ($element:expr, $type:ty, $($field:tt)+) => {
        (($element) as *const u8).wrapping_sub(::core::mem::offset_of!($type, $($field)+))
            as *mut $type
    };
}
#[macro_export]
macro_rules! WINE_RB_ENTRY_VALUE {
    ($($t:tt)*) => { $crate::RB_ENTRY_VALUE!($($t)*) };
}
pub use crate::{RB_ENTRY_VALUE, WINE_RB_ENTRY_VALUE};
// sdk/include/wine/rbtree.h: the static inline rb_* functions, ported from the same body the
// winerbtree-rust crate uses (jscript-rust cannot depend on that crate; its Cargo.toml is fixed).
pub const RB_FLAG_RED: u32 = 0x1;
        /// `typedef void (rb_traverse_func_t)(struct rb_entry *entry, void *context)`; a
        /// `rb_traverse_func_t *` parameter is this `Option<fn>`, which bindgen also uses.
        pub type rb_traverse_func_t = ::core::option::Option<
            unsafe extern "C" fn(entry: *mut rb_entry, context: *mut ::core::ffi::c_void),
        >;

        #[inline]
        pub unsafe fn rb_is_red(entry: *mut rb_entry) -> ::core::ffi::c_int {
            (!entry.is_null() && ((*entry).flags & RB_FLAG_RED) != 0) as ::core::ffi::c_int
        }

        #[inline]
        pub unsafe fn rb_rotate_left(tree: *mut rb_tree, e: *mut rb_entry) {
            let right = (*e).right;
            if (*e).parent.is_null() {
                (*tree).root = right;
            } else if (*(*e).parent).left == e {
                (*(*e).parent).left = right;
            } else {
                (*(*e).parent).right = right;
            }
            (*e).right = (*right).left;
            if !(*e).right.is_null() {
                (*(*e).right).parent = e;
            }
            (*right).left = e;
            (*right).parent = (*e).parent;
            (*e).parent = right;
        }

        #[inline]
        pub unsafe fn rb_rotate_right(tree: *mut rb_tree, e: *mut rb_entry) {
            let left = (*e).left;
            if (*e).parent.is_null() {
                (*tree).root = left;
            } else if (*(*e).parent).left == e {
                (*(*e).parent).left = left;
            } else {
                (*(*e).parent).right = left;
            }
            (*e).left = (*left).right;
            if !(*e).left.is_null() {
                (*(*e).left).parent = e;
            }
            (*left).right = e;
            (*left).parent = (*e).parent;
            (*e).parent = left;
        }

        #[inline]
        pub unsafe fn rb_flip_color(entry: *mut rb_entry) {
            (*entry).flags ^= RB_FLAG_RED;
            (*(*entry).left).flags ^= RB_FLAG_RED;
            (*(*entry).right).flags ^= RB_FLAG_RED;
        }

        #[inline]
        pub unsafe fn rb_head(mut iter: *mut rb_entry) -> *mut rb_entry {
            if iter.is_null() {
                return ::core::ptr::null_mut();
            }
            while !(*iter).left.is_null() {
                iter = (*iter).left;
            }
            iter
        }

        #[inline]
        pub unsafe fn rb_tail(mut iter: *mut rb_entry) -> *mut rb_entry {
            if iter.is_null() {
                return ::core::ptr::null_mut();
            }
            while !(*iter).right.is_null() {
                iter = (*iter).right;
            }
            iter
        }

        #[inline]
        pub unsafe fn rb_next(mut iter: *mut rb_entry) -> *mut rb_entry {
            if !(*iter).right.is_null() {
                return rb_head((*iter).right);
            }
            while !(*iter).parent.is_null() && (*(*iter).parent).right == iter {
                iter = (*iter).parent;
            }
            (*iter).parent
        }

        #[inline]
        pub unsafe fn rb_prev(mut iter: *mut rb_entry) -> *mut rb_entry {
            if !(*iter).left.is_null() {
                return rb_tail((*iter).left);
            }
            while !(*iter).parent.is_null() && (*(*iter).parent).left == iter {
                iter = (*iter).parent;
            }
            (*iter).parent
        }

        #[inline]
        pub unsafe fn rb_postorder_head(mut iter: *mut rb_entry) -> *mut rb_entry {
            if iter.is_null() {
                return ::core::ptr::null_mut();
            }
            loop {
                while !(*iter).left.is_null() {
                    iter = (*iter).left;
                }
                if (*iter).right.is_null() {
                    return iter;
                }
                iter = (*iter).right;
            }
        }

        #[inline]
        pub unsafe fn rb_postorder_next(iter: *mut rb_entry) -> *mut rb_entry {
            let parent = (*iter).parent;
            if parent.is_null() {
                return ::core::ptr::null_mut();
            }
            if iter == (*parent).right || (*parent).right.is_null() {
                return parent;
            }
            rb_postorder_head((*parent).right)
        }

        /// `RB_FOR_EACH_DESTRUCTOR(iter, next, tree) callback(iter, context);` -- the next
        /// cursor is taken BEFORE the callback, which may free the entry.
        #[inline]
        pub unsafe fn rb_postorder(
            tree: *mut rb_tree,
            callback: rb_traverse_func_t,
            context: *mut ::core::ffi::c_void,
        ) {
            let mut iter = rb_postorder_head((*tree).root);
            while !iter.is_null() {
                let next = rb_postorder_next(iter);
                (callback.unwrap_unchecked())(iter, context);
                iter = next;
            }
        }

        #[inline]
        pub unsafe fn rb_init(tree: *mut rb_tree, compare: rb_compare_func_t) {
            (*tree).compare = compare;
            (*tree).root = ::core::ptr::null_mut();
        }

        /// `RB_FOR_EACH(iter, tree) callback(iter, context);` (in order; the step reads the
        /// entry after the callback, as the C does).
        #[inline]
        pub unsafe fn rb_for_each_entry(
            tree: *mut rb_tree,
            callback: rb_traverse_func_t,
            context: *mut ::core::ffi::c_void,
        ) {
            let mut iter = rb_head((*tree).root);
            while !iter.is_null() {
                (callback.unwrap_unchecked())(iter, context);
                iter = rb_next(iter);
            }
        }

        #[inline]
        pub unsafe fn rb_destroy(
            tree: *mut rb_tree,
            callback: rb_traverse_func_t,
            context: *mut ::core::ffi::c_void,
        ) {
            // Postorder: the callback will likely free the entry.
            if callback.is_some() {
                rb_postorder(tree, callback, context);
            }
            (*tree).root = ::core::ptr::null_mut();
        }

        #[inline]
        pub unsafe fn rb_get(tree: *const rb_tree, key: *const ::core::ffi::c_void) -> *mut rb_entry {
            let mut entry = (*tree).root;
            while !entry.is_null() {
                let c = ((*tree).compare.unwrap_unchecked())(key, entry);
                if c == 0 {
                    return entry;
                }
                entry = if c < 0 { (*entry).left } else { (*entry).right };
            }
            ::core::ptr::null_mut()
        }

        #[inline]
        pub unsafe fn rb_put(
            tree: *mut rb_tree,
            key: *const ::core::ffi::c_void,
            mut entry: *mut rb_entry,
        ) -> ::core::ffi::c_int {
            let mut iter: *mut *mut rb_entry = ::core::ptr::addr_of_mut!((*tree).root);
            let mut parent = (*tree).root;
            while !(*iter).is_null() {
                parent = *iter;
                let c = ((*tree).compare.unwrap_unchecked())(key, parent);
                if c == 0 {
                    return -1;
                } else if c < 0 {
                    iter = ::core::ptr::addr_of_mut!((*parent).left);
                } else {
                    iter = ::core::ptr::addr_of_mut!((*parent).right);
                }
            }
            (*entry).flags = RB_FLAG_RED;
            (*entry).parent = parent;
            (*entry).left = ::core::ptr::null_mut();
            (*entry).right = ::core::ptr::null_mut();
            *iter = entry;

            while rb_is_red((*entry).parent) != 0 {
                let p = (*entry).parent;
                let g = (*p).parent;
                if p == (*g).left {
                    if rb_is_red((*g).right) != 0 {
                        rb_flip_color(g);
                        entry = g;
                    } else {
                        if entry == (*p).right {
                            entry = p;
                            rb_rotate_left(tree, entry);
                        }
                        (*(*entry).parent).flags &= !RB_FLAG_RED;
                        (*(*(*entry).parent).parent).flags |= RB_FLAG_RED;
                        rb_rotate_right(tree, (*(*entry).parent).parent);
                    }
                } else if rb_is_red((*g).left) != 0 {
                    rb_flip_color(g);
                    entry = g;
                } else {
                    if entry == (*p).left {
                        entry = p;
                        rb_rotate_right(tree, entry);
                    }
                    (*(*entry).parent).flags &= !RB_FLAG_RED;
                    (*(*(*entry).parent).parent).flags |= RB_FLAG_RED;
                    rb_rotate_left(tree, (*(*entry).parent).parent);
                }
            }
            (*(*tree).root).flags &= !RB_FLAG_RED;
            0
        }

        #[inline]
        pub unsafe fn rb_remove(tree: *mut rb_tree, entry: *mut rb_entry) {
            let mut iter: *mut rb_entry;
            let mut child: *mut rb_entry;
            let mut parent: *mut rb_entry;
            let mut w: *mut rb_entry;

            if !(*entry).right.is_null() && !(*entry).left.is_null() {
                iter = (*entry).right;
                while !(*iter).left.is_null() {
                    iter = (*iter).left;
                }
            } else {
                iter = entry;
            }

            child = if !(*iter).left.is_null() { (*iter).left } else { (*iter).right };

            if (*iter).parent.is_null() {
                (*tree).root = child;
            } else if iter == (*(*iter).parent).left {
                (*(*iter).parent).left = child;
            } else {
                (*(*iter).parent).right = child;
            }

            if !child.is_null() {
                (*child).parent = (*iter).parent;
            }
            parent = (*iter).parent;

            let need_fixup = rb_is_red(iter) == 0;

            if entry != iter {
                *iter = *entry;
                if (*iter).parent.is_null() {
                    (*tree).root = iter;
                } else if entry == (*(*iter).parent).left {
                    (*(*iter).parent).left = iter;
                } else {
                    (*(*iter).parent).right = iter;
                }
                if !(*iter).right.is_null() {
                    (*(*iter).right).parent = iter;
                }
                if !(*iter).left.is_null() {
                    (*(*iter).left).parent = iter;
                }
                if parent == entry {
                    parent = iter;
                }
            }

            if need_fixup {
                while !parent.is_null() && rb_is_red(child) == 0 {
                    if child == (*parent).left {
                        w = (*parent).right;
                        if rb_is_red(w) != 0 {
                            (*w).flags &= !RB_FLAG_RED;
                            (*parent).flags |= RB_FLAG_RED;
                            rb_rotate_left(tree, parent);
                            w = (*parent).right;
                        }
                        if rb_is_red((*w).left) != 0 || rb_is_red((*w).right) != 0 {
                            if rb_is_red((*w).right) == 0 {
                                (*(*w).left).flags &= !RB_FLAG_RED;
                                (*w).flags |= RB_FLAG_RED;
                                rb_rotate_right(tree, w);
                                w = (*parent).right;
                            }
                            (*w).flags = ((*w).flags & !RB_FLAG_RED)
                                | ((*parent).flags & RB_FLAG_RED);
                            (*parent).flags &= !RB_FLAG_RED;
                            if !(*w).right.is_null() {
                                (*(*w).right).flags &= !RB_FLAG_RED;
                            }
                            rb_rotate_left(tree, parent);
                            child = ::core::ptr::null_mut();
                            break;
                        }
                    } else {
                        w = (*parent).left;
                        if rb_is_red(w) != 0 {
                            (*w).flags &= !RB_FLAG_RED;
                            (*parent).flags |= RB_FLAG_RED;
                            rb_rotate_right(tree, parent);
                            w = (*parent).left;
                        }
                        if rb_is_red((*w).left) != 0 || rb_is_red((*w).right) != 0 {
                            if rb_is_red((*w).left) == 0 {
                                (*(*w).right).flags &= !RB_FLAG_RED;
                                (*w).flags |= RB_FLAG_RED;
                                rb_rotate_left(tree, w);
                                w = (*parent).left;
                            }
                            (*w).flags = ((*w).flags & !RB_FLAG_RED)
                                | ((*parent).flags & RB_FLAG_RED);
                            (*parent).flags &= !RB_FLAG_RED;
                            if !(*w).left.is_null() {
                                (*(*w).left).flags &= !RB_FLAG_RED;
                            }
                            rb_rotate_right(tree, parent);
                            child = ::core::ptr::null_mut();
                            break;
                        }
                    }
                    (*w).flags |= RB_FLAG_RED;
                    child = parent;
                    parent = (*child).parent;
                }
                if !child.is_null() {
                    (*child).flags &= !RB_FLAG_RED;
                }
            }

            if !(*tree).root.is_null() {
                (*(*tree).root).flags &= !RB_FLAG_RED;
            }
        }

        #[inline]
        pub unsafe fn rb_remove_key(tree: *mut rb_tree, key: *const ::core::ffi::c_void) {
            let entry = rb_get(tree, key);
            if !entry.is_null() {
                rb_remove(tree, entry);
            }
        }

        #[inline]
        pub unsafe fn rb_replace(tree: *mut rb_tree, dst: *mut rb_entry, src: *mut rb_entry) {
            (*src).parent = (*dst).parent;
            if (*src).parent.is_null() {
                (*tree).root = src;
            } else if (*(*dst).parent).left == dst {
                (*(*dst).parent).left = src;
            } else {
                (*(*dst).parent).right = src;
            }
            (*src).left = (*dst).left;
            if !(*src).left.is_null() {
                (*(*src).left).parent = src;
            }
            (*src).right = (*dst).right;
            if !(*src).right.is_null() {
                (*(*src).right).parent = src;
            }
            (*src).flags = (*dst).flags;
        }
pub use rb_destroy as wine_rb_destroy;
pub use rb_destroy as wine_rb_clear;
pub use rb_for_each_entry as wine_rb_for_each_entry;
pub use rb_get as wine_rb_get;
pub use rb_init as wine_rb_init;
pub use rb_put as wine_rb_put;
pub use rb_remove as wine_rb_remove;
pub use rb_remove_key as wine_rb_remove_key;
pub use rb_replace as wine_rb_replace;
// jsutils.c:1088 / local scope record of compile.c:68-73 (anonymous struct, named by c2rust).
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub locals: wine_rb_tree,
    pub locals_cnt: c_uint,
    pub ref_index: *mut c_uint,
}
// widl C wrapper for IServiceProvider::AddRef (inherited from IUnknown; the generated wrappers cover only own methods).
pub unsafe fn IServiceProvider_AddRef(This: *mut IServiceProvider) -> ULONG {
    ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This)
}
// sdk/include/psdk/winerror.h:3627 `DISP_E_PARAMNOTOPTIONAL _HRESULT_TYPEDEF_(0x8002000F)`.
pub const DISP_E_PARAMNOTOPTIONAL: HRESULT = ((0x8002000Fu32) as HRESULT);
// ==== end jscript-rust hand additions ====

// ==== port resolve: tree consensus (generated -- re-run `rustconv port resolve`) ====
pub const ARG_ADDR: instr_arg_type_t = instr_arg_type_t_ARG_ADDR; // island enum // gen:b44709ba09f0
pub const ARG_BSTR: instr_arg_type_t = instr_arg_type_t_ARG_BSTR; // island enum // gen:f4dfff40223e
pub const ARG_DBL: instr_arg_type_t = instr_arg_type_t_ARG_DBL; // island enum // gen:e591214c865b
pub const ARG_FUNC: instr_arg_type_t = instr_arg_type_t_ARG_FUNC; // island enum // gen:94646de19385
pub const ARG_INT: instr_arg_type_t = instr_arg_type_t_ARG_INT; // island enum // gen:e2595dd4e6e2
pub const ARG_NONE: instr_arg_type_t = instr_arg_type_t_ARG_NONE; // island enum // gen:a4953247d653
pub const ARG_STR: instr_arg_type_t = instr_arg_type_t_ARG_STR; // island enum // gen:48d106fc3f29
pub const ARG_UINT: instr_arg_type_t = instr_arg_type_t_ARG_UINT; // island enum // gen:c91bc961fd09
pub const CC_STDCALL: tagCALLCONV = tagCALLCONV_CC_STDCALL; // island enum // gen:f1d14783859d
pub const CLSCTX_INPROC_SERVER: DWORD = 0x1; // acppage-rust/src/prelude.rs // gen:b43ac871f918
pub const CLSCTX_LOCAL_SERVER: DWORD = 0x4; // mmc_new-rust/src/prelude.rs // gen:2b6f24a92212
pub const DESCKIND_FUNCDESC: tagDESCKIND = tagDESCKIND_DESCKIND_FUNCDESC; // island enum // gen:1cbc1d2a1239
pub const DESCKIND_VARDESC: tagDESCKIND = tagDESCKIND_DESCKIND_VARDESC; // island enum // gen:816cf2d18950
pub const EXPR_ADD: expression_type_t = expression_type_t_EXPR_ADD; // island enum // gen:9e0e90445431
pub const EXPR_AND: expression_type_t = expression_type_t_EXPR_AND; // island enum // gen:0e1bd28fa369
pub const EXPR_ARRAY: expression_type_t = expression_type_t_EXPR_ARRAY; // island enum // gen:23755a7e663f
pub const EXPR_ARRAYLIT: expression_type_t = expression_type_t_EXPR_ARRAYLIT; // island enum // gen:14b3ae83085b
pub const EXPR_ASSIGN: expression_type_t = expression_type_t_EXPR_ASSIGN; // island enum // gen:9f8dce2adc1f
pub const EXPR_ASSIGNADD: expression_type_t = expression_type_t_EXPR_ASSIGNADD; // island enum // gen:2bdc3511b5e1
pub const EXPR_ASSIGNAND: expression_type_t = expression_type_t_EXPR_ASSIGNAND; // island enum // gen:668bd9c1ab4a
pub const EXPR_ASSIGNDIV: expression_type_t = expression_type_t_EXPR_ASSIGNDIV; // island enum // gen:0ae05fbfedc2
pub const EXPR_ASSIGNLSHIFT: expression_type_t = expression_type_t_EXPR_ASSIGNLSHIFT; // island enum // gen:0ef2a314e200
pub const EXPR_ASSIGNMOD: expression_type_t = expression_type_t_EXPR_ASSIGNMOD; // island enum // gen:6b7b7c4aa1c0
pub const EXPR_ASSIGNMUL: expression_type_t = expression_type_t_EXPR_ASSIGNMUL; // island enum // gen:457c9f1f56c1
pub const EXPR_ASSIGNOR: expression_type_t = expression_type_t_EXPR_ASSIGNOR; // island enum // gen:ff7f8ebd6879
pub const EXPR_ASSIGNRRSHIFT: expression_type_t = expression_type_t_EXPR_ASSIGNRRSHIFT; // island enum // gen:6524ad09aea4
pub const EXPR_ASSIGNRSHIFT: expression_type_t = expression_type_t_EXPR_ASSIGNRSHIFT; // island enum // gen:a74781fe1b5a
pub const EXPR_ASSIGNSUB: expression_type_t = expression_type_t_EXPR_ASSIGNSUB; // island enum // gen:3da1d43f5945
pub const EXPR_ASSIGNXOR: expression_type_t = expression_type_t_EXPR_ASSIGNXOR; // island enum // gen:3d1a65f32a76
pub const EXPR_BAND: expression_type_t = expression_type_t_EXPR_BAND; // island enum // gen:27b2b0443e37
pub const EXPR_BITNEG: expression_type_t = expression_type_t_EXPR_BITNEG; // island enum // gen:f5b03d05c9f0
pub const EXPR_BOR: expression_type_t = expression_type_t_EXPR_BOR; // island enum // gen:d07b1e4ca6a4
pub const EXPR_BXOR: expression_type_t = expression_type_t_EXPR_BXOR; // island enum // gen:66075cf09ef2
pub const EXPR_CALL: expression_type_t = expression_type_t_EXPR_CALL; // island enum // gen:6507b0d0e28d
pub const EXPR_COMMA: expression_type_t = expression_type_t_EXPR_COMMA; // island enum // gen:1a547f8e6621
pub const EXPR_COND: expression_type_t = expression_type_t_EXPR_COND; // island enum // gen:a8c1debe90c5
pub const EXPR_DELETE: expression_type_t = expression_type_t_EXPR_DELETE; // island enum // gen:dcc0a5e1d27d
pub const EXPR_DIV: expression_type_t = expression_type_t_EXPR_DIV; // island enum // gen:f7a8f87cce6c
pub const EXPR_EQ: expression_type_t = expression_type_t_EXPR_EQ; // island enum // gen:5ecdadd79f9c
pub const EXPR_EQEQ: expression_type_t = expression_type_t_EXPR_EQEQ; // island enum // gen:15c5be787a38
pub const EXPR_FUNC: expression_type_t = expression_type_t_EXPR_FUNC; // island enum // gen:456fc70b1f9f
pub const EXPR_GREATER: expression_type_t = expression_type_t_EXPR_GREATER; // island enum // gen:ff0cc54d119d
pub const EXPR_GREATEREQ: expression_type_t = expression_type_t_EXPR_GREATEREQ; // island enum // gen:bb755e9c7005
pub const EXPR_IDENT: expression_type_t = expression_type_t_EXPR_IDENT; // island enum // gen:55c8a1d89c2a
pub const EXPR_IN: expression_type_t = expression_type_t_EXPR_IN; // island enum // gen:545ee60c8d5a
pub const EXPR_INSTANCEOF: expression_type_t = expression_type_t_EXPR_INSTANCEOF; // island enum // gen:bafc8c43da7b
pub const EXPR_LESS: expression_type_t = expression_type_t_EXPR_LESS; // island enum // gen:98f65eedc78b
pub const EXPR_LESSEQ: expression_type_t = expression_type_t_EXPR_LESSEQ; // island enum // gen:581fc5aedee9
pub const EXPR_LITERAL: expression_type_t = expression_type_t_EXPR_LITERAL; // island enum // gen:229c751f91e1
pub const EXPR_LOGNEG: expression_type_t = expression_type_t_EXPR_LOGNEG; // island enum // gen:a71cbca15c2f
pub const EXPR_LSHIFT: expression_type_t = expression_type_t_EXPR_LSHIFT; // island enum // gen:de181aa487ae
pub const EXPR_MEMBER: expression_type_t = expression_type_t_EXPR_MEMBER; // island enum // gen:b0339adb17c0
pub const EXPR_MINUS: expression_type_t = expression_type_t_EXPR_MINUS; // island enum // gen:97a3acef5013
pub const EXPR_MOD: expression_type_t = expression_type_t_EXPR_MOD; // island enum // gen:4f7ff9972a3f
pub const EXPR_MUL: expression_type_t = expression_type_t_EXPR_MUL; // island enum // gen:d32e8eda7f21
pub const EXPR_NEW: expression_type_t = expression_type_t_EXPR_NEW; // island enum // gen:a0ed2ac1a8c9
pub const EXPR_NOTEQ: expression_type_t = expression_type_t_EXPR_NOTEQ; // island enum // gen:976df4dac534
pub const EXPR_NOTEQEQ: expression_type_t = expression_type_t_EXPR_NOTEQEQ; // island enum // gen:1cae4eab34fa
pub const EXPR_OR: expression_type_t = expression_type_t_EXPR_OR; // island enum // gen:5f21e64eb2d9
pub const EXPR_PLUS: expression_type_t = expression_type_t_EXPR_PLUS; // island enum // gen:922c6b9a3f46
pub const EXPR_POSTDEC: expression_type_t = expression_type_t_EXPR_POSTDEC; // island enum // gen:f1ce54eb9c7d
pub const EXPR_POSTINC: expression_type_t = expression_type_t_EXPR_POSTINC; // island enum // gen:4f9d8b825e47
pub const EXPR_PREDEC: expression_type_t = expression_type_t_EXPR_PREDEC; // island enum // gen:b45bd0b200c9
pub const EXPR_PREINC: expression_type_t = expression_type_t_EXPR_PREINC; // island enum // gen:9ae9024be599
pub const EXPR_PROPVAL: expression_type_t = expression_type_t_EXPR_PROPVAL; // island enum // gen:f5218c687c25
pub const EXPR_RRSHIFT: expression_type_t = expression_type_t_EXPR_RRSHIFT; // island enum // gen:8b6dd02cd92b
pub const EXPR_RSHIFT: expression_type_t = expression_type_t_EXPR_RSHIFT; // island enum // gen:8ea32da198f6
pub const EXPR_SUB: expression_type_t = expression_type_t_EXPR_SUB; // island enum // gen:3c1507bdf91a
pub const EXPR_THIS: expression_type_t = expression_type_t_EXPR_THIS; // island enum // gen:da505fc8887d
pub const EXPR_TYPEOF: expression_type_t = expression_type_t_EXPR_TYPEOF; // island enum // gen:60f2b7946fd3
pub const EXPR_VOID: expression_type_t = expression_type_t_EXPR_VOID; // island enum // gen:eb6aa4d3be7f
pub const FUNC_DISPATCH: tagFUNCKIND = tagFUNCKIND_FUNC_DISPATCH; // island enum // gen:16397fbe9ef1
pub const GC_TRAVERSE: gc_traverse_op = gc_traverse_op_GC_TRAVERSE; // island enum // gen:b3a36f7b8722
pub const GC_TRAVERSE_SPECULATIVELY: gc_traverse_op = gc_traverse_op_GC_TRAVERSE_SPECULATIVELY; // island enum // gen:bbd3216041af
pub const GC_TRAVERSE_UNLINK: gc_traverse_op = gc_traverse_op_GC_TRAVERSE_UNLINK; // island enum // gen:ca666f0a7440
pub const HINT_NUMBER: hint_t = hint_t_HINT_NUMBER; // island enum // gen:15221887ce3e
pub const HINT_STRING: hint_t = hint_t_HINT_STRING; // island enum // gen:b847b9d55ff9
pub const INT32_MAX: u32 = 2147483647; // mf-rust/src/types_amd64.rs // gen:2cc06e991ff4
pub const INT_MAX: u32 = 2147483647; // comctl32-rust/src/prelude.rs // gen:e4589e538318
pub const INT_MIN: i32 = 0x80000000_u32 as i32; // comctl32-rust/src/prelude.rs // gen:9b57f18ff50f
pub const INVOKE_FUNC: tagINVOKEKIND = tagINVOKEKIND_INVOKE_FUNC; // island enum // gen:451893ebf5c2
pub const INVOKE_PROPERTYGET: tagINVOKEKIND = tagINVOKEKIND_INVOKE_PROPERTYGET; // island enum // gen:e24d2cc0647f
pub const JSCLASS_ARGUMENTS: jsclass_t = jsclass_t_JSCLASS_ARGUMENTS; // island enum // gen:43386779e5ab
pub const JSCLASS_ARRAY: jsclass_t = jsclass_t_JSCLASS_ARRAY; // island enum // gen:08494a13be2b
pub const JSCLASS_ARRAYBUFFER: jsclass_t = jsclass_t_JSCLASS_ARRAYBUFFER; // island enum // gen:a4fc5ca52237
pub const JSCLASS_BOOLEAN: jsclass_t = jsclass_t_JSCLASS_BOOLEAN; // island enum // gen:06c98c8f58ea
pub const JSCLASS_DATAVIEW: jsclass_t = jsclass_t_JSCLASS_DATAVIEW; // island enum // gen:af621d2ce632
pub const JSCLASS_DATE: jsclass_t = jsclass_t_JSCLASS_DATE; // island enum // gen:0e3ca405a759
pub const JSCLASS_ENUMERATOR: jsclass_t = jsclass_t_JSCLASS_ENUMERATOR; // island enum // gen:d92a204bd054
pub const JSCLASS_ERROR: jsclass_t = jsclass_t_JSCLASS_ERROR; // island enum // gen:18b22c8511cc
pub const JSCLASS_FUNCTION: jsclass_t = jsclass_t_JSCLASS_FUNCTION; // island enum // gen:c980d3257392
pub const JSCLASS_GLOBAL: jsclass_t = jsclass_t_JSCLASS_GLOBAL; // island enum // gen:f9aaccdef423
pub const JSCLASS_HOST: jsclass_t = jsclass_t_JSCLASS_HOST; // island enum // gen:1dfb3580a1af
pub const JSCLASS_JSON: jsclass_t = jsclass_t_JSCLASS_JSON; // island enum // gen:0e0925d17aed
pub const JSCLASS_MAP: jsclass_t = jsclass_t_JSCLASS_MAP; // island enum // gen:c8d9f96f6c76
pub const JSCLASS_MATH: jsclass_t = jsclass_t_JSCLASS_MATH; // island enum // gen:698b451223a1
pub const JSCLASS_NONE: jsclass_t = jsclass_t_JSCLASS_NONE; // island enum // gen:228388be159e
pub const JSCLASS_NUMBER: jsclass_t = jsclass_t_JSCLASS_NUMBER; // island enum // gen:e5887e39da38
pub const JSCLASS_OBJECT: jsclass_t = jsclass_t_JSCLASS_OBJECT; // island enum // gen:4c8b83f19f74
pub const JSCLASS_REGEXP: jsclass_t = jsclass_t_JSCLASS_REGEXP; // island enum // gen:97faadb09a23
pub const JSCLASS_SET: jsclass_t = jsclass_t_JSCLASS_SET; // island enum // gen:c12d2617d52b
pub const JSCLASS_STRING: jsclass_t = jsclass_t_JSCLASS_STRING; // island enum // gen:2e84dbae3dd2
pub const JSCLASS_VBARRAY: jsclass_t = jsclass_t_JSCLASS_VBARRAY; // island enum // gen:9223f4a80b67
pub const JSCLASS_WEAKMAP: jsclass_t = jsclass_t_JSCLASS_WEAKMAP; // island enum // gen:6eb1967f6989
pub const JSDISP_ENUM_ALL: jsdisp_enum_type = jsdisp_enum_type_JSDISP_ENUM_ALL; // island enum // gen:4b4cb629b74a
pub const JSDISP_ENUM_OWN: jsdisp_enum_type = jsdisp_enum_type_JSDISP_ENUM_OWN; // island enum // gen:79506125b408
pub const JSDISP_ENUM_OWN_ENUMERABLE: jsdisp_enum_type = jsdisp_enum_type_JSDISP_ENUM_OWN_ENUMERABLE; // island enum // gen:6250bd3ccf29
pub const JSSTR_HEAP: jsstr_tag_t = jsstr_tag_t_JSSTR_HEAP; // island enum // gen:8f340b231f64
pub const JSSTR_INLINE: jsstr_tag_t = jsstr_tag_t_JSSTR_INLINE; // island enum // gen:254082eb7363
pub const JSSTR_ROPE: jsstr_tag_t = jsstr_tag_t_JSSTR_ROPE; // island enum // gen:70fe2355927d
pub const JSV_BOOL: jsval_type_t = jsval_type_t_JSV_BOOL; // island enum // gen:1ea9c2f67e5a
pub const JSV_NULL: jsval_type_t = jsval_type_t_JSV_NULL; // island enum // gen:d194405c3403
pub const JSV_NUMBER: jsval_type_t = jsval_type_t_JSV_NUMBER; // island enum // gen:f3d43cc2f054
pub const JSV_OBJECT: jsval_type_t = jsval_type_t_JSV_OBJECT; // island enum // gen:71283e177649
pub const JSV_STRING: jsval_type_t = jsval_type_t_JSV_STRING; // island enum // gen:08f3601e9a1d
pub const JSV_UNDEFINED: jsval_type_t = jsval_type_t_JSV_UNDEFINED; // island enum // gen:1086a73a2779
pub const JSV_VARIANT: jsval_type_t = jsval_type_t_JSV_VARIANT; // island enum // gen:f859d11bae36
pub const LT_BOOL: literal_type_t = literal_type_t_LT_BOOL; // island enum // gen:2c9a31aa98ce
pub const LT_DOUBLE: literal_type_t = literal_type_t_LT_DOUBLE; // island enum // gen:0812fc127bf2
pub const LT_NULL: literal_type_t = literal_type_t_LT_NULL; // island enum // gen:cea3b5590d19
pub const LT_REGEXP: literal_type_t = literal_type_t_LT_REGEXP; // island enum // gen:226abf6f1357
pub const LT_STRING: literal_type_t = literal_type_t_LT_STRING; // island enum // gen:14851b1e7595
pub const NO_HINT: hint_t = hint_t_NO_HINT; // island enum // gen:7e4dc3f5add6
pub const OP_LAST: jsop_t = jsop_t_OP_LAST; // island enum // gen:7329b7d9d37a
pub const OP_add: jsop_t = jsop_t_OP_add; // island enum // gen:b2b27f284f16
pub const OP_and: jsop_t = jsop_t_OP_and; // island enum // gen:58089d471b3c
pub const OP_array: jsop_t = jsop_t_OP_array; // island enum // gen:62354828f4ae
pub const OP_assign: jsop_t = jsop_t_OP_assign; // island enum // gen:4f46253a7e9c
pub const OP_assign_call: jsop_t = jsop_t_OP_assign_call; // island enum // gen:f48dc3830ed5
pub const OP_bneg: jsop_t = jsop_t_OP_bneg; // island enum // gen:8a713b7dc2d1
pub const OP_bool: jsop_t = jsop_t_OP_bool; // island enum // gen:37510d655b54
pub const OP_call: jsop_t = jsop_t_OP_call; // island enum // gen:0f1ed45e5cc5
pub const OP_call_eval: jsop_t = jsop_t_OP_call_eval; // island enum // gen:871cbda7ab63
pub const OP_call_member: jsop_t = jsop_t_OP_call_member; // island enum // gen:eec4a4b7274b
pub const OP_carray: jsop_t = jsop_t_OP_carray; // island enum // gen:42495e98ea9b
pub const OP_carray_set: jsop_t = jsop_t_OP_carray_set; // island enum // gen:5216cebaf1d6
pub const OP_case: jsop_t = jsop_t_OP_case; // island enum // gen:11db37bb3dd2
pub const OP_cnd_nz: jsop_t = jsop_t_OP_cnd_nz; // island enum // gen:26b744163631
pub const OP_cnd_z: jsop_t = jsop_t_OP_cnd_z; // island enum // gen:4e35cb246f34
pub const OP_delete: jsop_t = jsop_t_OP_delete; // island enum // gen:5a8e4a0473a8
pub const OP_delete_ident: jsop_t = jsop_t_OP_delete_ident; // island enum // gen:1d90a66aa6be
pub const OP_div: jsop_t = jsop_t_OP_div; // island enum // gen:9ea0ee07895e
pub const OP_double: jsop_t = jsop_t_OP_double; // island enum // gen:4156a54f40a2
pub const OP_end_finally: jsop_t = jsop_t_OP_end_finally; // island enum // gen:d2992595860d
pub const OP_enter_catch: jsop_t = jsop_t_OP_enter_catch; // island enum // gen:a4a7b9b85646
pub const OP_eq2: jsop_t = jsop_t_OP_eq2; // island enum // gen:b910a0b015f4
pub const OP_eq: jsop_t = jsop_t_OP_eq; // island enum // gen:3a730425a415
pub const OP_forin: jsop_t = jsop_t_OP_forin; // island enum // gen:74cb263acd6f
pub const OP_func: jsop_t = jsop_t_OP_func; // island enum // gen:3d5582862dbb
pub const OP_gt: jsop_t = jsop_t_OP_gt; // island enum // gen:9f9ca0f993dd
pub const OP_gteq: jsop_t = jsop_t_OP_gteq; // island enum // gen:b41f7f4899e8
pub const OP_ident: jsop_t = jsop_t_OP_ident; // island enum // gen:27742ca283b7
pub const OP_identid: jsop_t = jsop_t_OP_identid; // island enum // gen:b6e4d14ac3ac
pub const OP_in: jsop_t = jsop_t_OP_in; // island enum // gen:2e6cf0773d1f
pub const OP_instanceof: jsop_t = jsop_t_OP_instanceof; // island enum // gen:a16b6ac7c68f
pub const OP_int: jsop_t = jsop_t_OP_int; // island enum // gen:074128d6dcf9
pub const OP_jmp: jsop_t = jsop_t_OP_jmp; // island enum // gen:95ae78656ec2
pub const OP_jmp_z: jsop_t = jsop_t_OP_jmp_z; // island enum // gen:104ee0163a8a
pub const OP_local: jsop_t = jsop_t_OP_local; // island enum // gen:4b46dcbb5112
pub const OP_local_ref: jsop_t = jsop_t_OP_local_ref; // island enum // gen:cfed099abb31
pub const OP_lshift: jsop_t = jsop_t_OP_lshift; // island enum // gen:9370a773326a
pub const OP_lt: jsop_t = jsop_t_OP_lt; // island enum // gen:d1c23729ab67
pub const OP_lteq: jsop_t = jsop_t_OP_lteq; // island enum // gen:ab57a090c8e0
pub const OP_member: jsop_t = jsop_t_OP_member; // island enum // gen:1ccd40b75669
pub const OP_memberid: jsop_t = jsop_t_OP_memberid; // island enum // gen:2a6de9270754
pub const OP_minus: jsop_t = jsop_t_OP_minus; // island enum // gen:918b4ce11b2e
pub const OP_mod: jsop_t = jsop_t_OP_mod; // island enum // gen:cc58dc40c139
pub const OP_mul: jsop_t = jsop_t_OP_mul; // island enum // gen:272ceba22724
pub const OP_neg: jsop_t = jsop_t_OP_neg; // island enum // gen:9a106559069d
pub const OP_neq2: jsop_t = jsop_t_OP_neq2; // island enum // gen:afb3a5f39278
pub const OP_neq: jsop_t = jsop_t_OP_neq; // island enum // gen:0a1548f7be5c
pub const OP_new: jsop_t = jsop_t_OP_new; // island enum // gen:b13bf01135be
pub const OP_new_obj: jsop_t = jsop_t_OP_new_obj; // island enum // gen:6e05b8cd9c11
pub const OP_null: jsop_t = jsop_t_OP_null; // island enum // gen:8c8bc89c00c6
pub const OP_obj_prop: jsop_t = jsop_t_OP_obj_prop; // island enum // gen:887336005f70
pub const OP_or: jsop_t = jsop_t_OP_or; // island enum // gen:752984f89fd1
pub const OP_pop: jsop_t = jsop_t_OP_pop; // island enum // gen:e7267549cc6a
pub const OP_pop_except: jsop_t = jsop_t_OP_pop_except; // island enum // gen:4ed1cc34ad65
pub const OP_pop_scope: jsop_t = jsop_t_OP_pop_scope; // island enum // gen:a6c753e18e30
pub const OP_postinc: jsop_t = jsop_t_OP_postinc; // island enum // gen:f23f9fc86983
pub const OP_preinc: jsop_t = jsop_t_OP_preinc; // island enum // gen:47963ef7f723
pub const OP_push_acc: jsop_t = jsop_t_OP_push_acc; // island enum // gen:cae8aae353e2
pub const OP_push_block_scope: jsop_t = jsop_t_OP_push_block_scope; // island enum // gen:3d1cba46f5c0
pub const OP_push_except: jsop_t = jsop_t_OP_push_except; // island enum // gen:ae10517eafc3
pub const OP_push_with_scope: jsop_t = jsop_t_OP_push_with_scope; // island enum // gen:bac43d98e091
pub const OP_refval: jsop_t = jsop_t_OP_refval; // island enum // gen:93faf06f6177
pub const OP_regexp: jsop_t = jsop_t_OP_regexp; // island enum // gen:e77ad91035fd
pub const OP_ret: jsop_t = jsop_t_OP_ret; // island enum // gen:d2ae44761b90
pub const OP_rshift2: jsop_t = jsop_t_OP_rshift2; // island enum // gen:6ec1192b7dc9
pub const OP_rshift: jsop_t = jsop_t_OP_rshift; // island enum // gen:ea32d2a8ba17
pub const OP_set_member: jsop_t = jsop_t_OP_set_member; // island enum // gen:1c0bafde2deb
pub const OP_setret: jsop_t = jsop_t_OP_setret; // island enum // gen:ad45c2161c11
pub const OP_str: jsop_t = jsop_t_OP_str; // island enum // gen:245e87828ef0
pub const OP_sub: jsop_t = jsop_t_OP_sub; // island enum // gen:38b71b4246a9
pub const OP_this: jsop_t = jsop_t_OP_this; // island enum // gen:4c9705349dee
pub const OP_throw: jsop_t = jsop_t_OP_throw; // island enum // gen:14071bf1814e
pub const OP_throw_ref: jsop_t = jsop_t_OP_throw_ref; // island enum // gen:808e944d4e8e
pub const OP_throw_type: jsop_t = jsop_t_OP_throw_type; // island enum // gen:0f7697562d5b
pub const OP_to_string: jsop_t = jsop_t_OP_to_string; // island enum // gen:60d577c22e3d
pub const OP_tonum: jsop_t = jsop_t_OP_tonum; // island enum // gen:96abdc9ebbd6
pub const OP_typeof: jsop_t = jsop_t_OP_typeof; // island enum // gen:87bf5af5914c
pub const OP_typeofid: jsop_t = jsop_t_OP_typeofid; // island enum // gen:b76a982bce67
pub const OP_typeofident: jsop_t = jsop_t_OP_typeofident; // island enum // gen:266c33cb0a1d
pub const OP_void: jsop_t = jsop_t_OP_void; // island enum // gen:1ee1284d7621
pub const OP_xor: jsop_t = jsop_t_OP_xor; // island enum // gen:8f2b336e014b
pub const PROPERTY_DEFINITION_GETTER: property_definition_type_t = property_definition_type_t_PROPERTY_DEFINITION_GETTER; // island enum // gen:52f923767e07
pub const PROPERTY_DEFINITION_VALUE: property_definition_type_t = property_definition_type_t_PROPERTY_DEFINITION_VALUE; // island enum // gen:f402e0da456c
pub const SCRIPTSTATE_CLOSED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_CLOSED; // island enum // gen:184f17be0d9d
pub const SCRIPTSTATE_CONNECTED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_CONNECTED; // island enum // gen:1a5641009f74
pub const SCRIPTSTATE_DISCONNECTED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_DISCONNECTED; // island enum // gen:c6169c3ccf1e
pub const SCRIPTSTATE_INITIALIZED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_INITIALIZED; // island enum // gen:350853ea95ad
pub const SCRIPTSTATE_STARTED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_STARTED; // island enum // gen:29d0ddcfaa76
pub const SCRIPTSTATE_UNINITIALIZED: tagSCRIPTSTATE = tagSCRIPTSTATE_SCRIPTSTATE_UNINITIALIZED; // island enum // gen:8f9c5b8c171c
pub const STAT_BLOCK: statement_type_t = statement_type_t_STAT_BLOCK; // island enum // gen:cc66d0913096
pub const STAT_BREAK: statement_type_t = statement_type_t_STAT_BREAK; // island enum // gen:82c4c6145a77
pub const STAT_CONTINUE: statement_type_t = statement_type_t_STAT_CONTINUE; // island enum // gen:4a984c45a1e3
pub const STAT_EMPTY: statement_type_t = statement_type_t_STAT_EMPTY; // island enum // gen:a45b0c247ac1
pub const STAT_EXPR: statement_type_t = statement_type_t_STAT_EXPR; // island enum // gen:103d69539c0c
pub const STAT_FOR: statement_type_t = statement_type_t_STAT_FOR; // island enum // gen:b2e5b2d0e718
pub const STAT_FORIN: statement_type_t = statement_type_t_STAT_FORIN; // island enum // gen:58dfa8cd8973
pub const STAT_IF: statement_type_t = statement_type_t_STAT_IF; // island enum // gen:7bbb04ccc51e
pub const STAT_LABEL: statement_type_t = statement_type_t_STAT_LABEL; // island enum // gen:54694b75a374
pub const STAT_RETURN: statement_type_t = statement_type_t_STAT_RETURN; // island enum // gen:c9acd8eb06c5
pub const STAT_SWITCH: statement_type_t = statement_type_t_STAT_SWITCH; // island enum // gen:e92432f85690
pub const STAT_THROW: statement_type_t = statement_type_t_STAT_THROW; // island enum // gen:907f7d5f6d3e
pub const STAT_TRY: statement_type_t = statement_type_t_STAT_TRY; // island enum // gen:3db86066a871
pub const STAT_VAR: statement_type_t = statement_type_t_STAT_VAR; // island enum // gen:0490bcc30971
pub const STAT_WHILE: statement_type_t = statement_type_t_STAT_WHILE; // island enum // gen:18f5257027bc
pub const STAT_WITH: statement_type_t = statement_type_t_STAT_WITH; // island enum // gen:2614264bde3d
pub const TKIND_DISPATCH: tagTYPEKIND = tagTYPEKIND_TKIND_DISPATCH; // island enum // gen:10d973a9eaa4
pub const TLS_OUT_OF_INDEXES: DWORD = 0xFFFF_FFFF; // d3dwine-rust/src/prelude.rs // gen:309ce9a2b83e
pub const TYPEFLAG_FDISPATCHABLE: tagTYPEFLAGS = tagTYPEFLAGS_TYPEFLAG_FDISPATCHABLE; // island enum // gen:8a01d9f4dde6
pub const UINT_MAX: u32 = 4294967295; // comctl32-rust/src/prelude.rs // gen:1b06153cd4a1
pub const VAR_DISPATCH: tagVARKIND = tagVARKIND_VAR_DISPATCH; // island enum // gen:f612c1e1309c
pub const VT_ARRAY: VARTYPE = 0x2000; // activeds-rust/src/prelude.rs // gen:a9097ddff745
pub const VT_BYREF: u16 = 16384; // oleaut32-rust/src/consts.rs // gen:fef12dda33a6
pub const VT_VARIANT: u16 = 12; // activeds-rust/src/prelude.rs // gen:3d19dd1e00fe
pub const kBREAK: parser_tokentype = parser_tokentype_kBREAK; // island enum // gen:b7f6b1cc7435
pub const kCASE: parser_tokentype = parser_tokentype_kCASE; // island enum // gen:96791025550c
pub const kCATCH: parser_tokentype = parser_tokentype_kCATCH; // island enum // gen:e8bc1334d32a
pub const kCONST: parser_tokentype = parser_tokentype_kCONST; // island enum // gen:ca5a1e54f238
pub const kCONTINUE: parser_tokentype = parser_tokentype_kCONTINUE; // island enum // gen:6128e75a9542
pub const kDCOL: parser_tokentype = parser_tokentype_kDCOL; // island enum // gen:d0d4f0842f47
pub const kDEFAULT: parser_tokentype = parser_tokentype_kDEFAULT; // island enum // gen:8ddec074f19a
pub const kDELETE: parser_tokentype = parser_tokentype_kDELETE; // island enum // gen:78116f44f64a
pub const kDIVEQ: parser_tokentype = parser_tokentype_kDIVEQ; // island enum // gen:ca57580f4f9e
pub const kDO: parser_tokentype = parser_tokentype_kDO; // island enum // gen:b0c34fbae90d
pub const kELSE: parser_tokentype = parser_tokentype_kELSE; // island enum // gen:aad7cb6bd251
pub const kFALSE: parser_tokentype = parser_tokentype_kFALSE; // island enum // gen:43280159d0e6
pub const kFINALLY: parser_tokentype = parser_tokentype_kFINALLY; // island enum // gen:15b8febf1205
pub const kFOR: parser_tokentype = parser_tokentype_kFOR; // island enum // gen:fab32b0d248c
pub const kFUNCTION: parser_tokentype = parser_tokentype_kFUNCTION; // island enum // gen:d20f2a789f1b
pub const kGET: parser_tokentype = parser_tokentype_kGET; // island enum // gen:c68055780543
pub const kIF: parser_tokentype = parser_tokentype_kIF; // island enum // gen:b7da29cb517d
pub const kIN: parser_tokentype = parser_tokentype_kIN; // island enum // gen:ed3cfe957de4
pub const kINSTANCEOF: parser_tokentype = parser_tokentype_kINSTANCEOF; // island enum // gen:9b0749c3a184
pub const kLET: parser_tokentype = parser_tokentype_kLET; // island enum // gen:47f8db508707
pub const kNEW: parser_tokentype = parser_tokentype_kNEW; // island enum // gen:abef142862eb
pub const kNULL: parser_tokentype = parser_tokentype_kNULL; // island enum // gen:6f718a119616
pub const kRETURN: parser_tokentype = parser_tokentype_kRETURN; // island enum // gen:0e5517aa8d30
pub const kSET: parser_tokentype = parser_tokentype_kSET; // island enum // gen:ce366b5b13a1
pub const kSWITCH: parser_tokentype = parser_tokentype_kSWITCH; // island enum // gen:d9498a4b3094
pub const kTHIS: parser_tokentype = parser_tokentype_kTHIS; // island enum // gen:ab407ac24b02
pub const kTHROW: parser_tokentype = parser_tokentype_kTHROW; // island enum // gen:10e879d77335
pub const kTRUE: parser_tokentype = parser_tokentype_kTRUE; // island enum // gen:e84e64267029
pub const kTRY: parser_tokentype = parser_tokentype_kTRY; // island enum // gen:b9e1cb8fd485
pub const kTYPEOF: parser_tokentype = parser_tokentype_kTYPEOF; // island enum // gen:748d90e64501
pub const kVAR: parser_tokentype = parser_tokentype_kVAR; // island enum // gen:a39fa011cf68
pub const kVOID: parser_tokentype = parser_tokentype_kVOID; // island enum // gen:dea9a5795348
pub const kWHILE: parser_tokentype = parser_tokentype_kWHILE; // island enum // gen:633a25b37824
pub const kWITH: parser_tokentype = parser_tokentype_kWITH; // island enum // gen:16f0e71759a2
pub const tANDAND: parser_tokentype = parser_tokentype_tANDAND; // island enum // gen:ecefea34025d
pub const tAssignOper: parser_tokentype = parser_tokentype_tAssignOper; // island enum // gen:1f808210629a
pub const tBooleanLiteral: parser_tokentype = parser_tokentype_tBooleanLiteral; // island enum // gen:53f5519bce57
pub const tDEC: parser_tokentype = parser_tokentype_tDEC; // island enum // gen:cbe4b1f35bee
pub const tEqOper: parser_tokentype = parser_tokentype_tEqOper; // island enum // gen:9002934f48d5
pub const tHTMLCOMMENT: parser_tokentype = parser_tokentype_tHTMLCOMMENT; // island enum // gen:6ad8a1a491b8
pub const tINC: parser_tokentype = parser_tokentype_tINC; // island enum // gen:37fe7ec5ac9a
pub const tIdentifier: parser_tokentype = parser_tokentype_tIdentifier; // island enum // gen:d4ff609c91a1
pub const tNumericLiteral: parser_tokentype = parser_tokentype_tNumericLiteral; // island enum // gen:95127b63f139
pub const tOROR: parser_tokentype = parser_tokentype_tOROR; // island enum // gen:e857781aca2d
pub const tRelOper: parser_tokentype = parser_tokentype_tRelOper; // island enum // gen:a54750650654
pub const tShiftOper: parser_tokentype = parser_tokentype_tShiftOper; // island enum // gen:840e1b4673c8
pub const tStringLiteral: parser_tokentype = parser_tokentype_tStringLiteral; // island enum // gen:25913bac5e0d
extern "C" {
    pub fn __wine_dbg_get_channel_flags(channel: *mut __wine_debug_channel) -> ::core::ffi::c_uchar; // winegdi-rust/src/types_i386.rs // gen:87d449b869a7
    pub fn _finite(x: f64) -> i32; // calc-rust/src/prelude.rs // gen:fbba3be37245
    pub fn _isnan(x: f64) -> i32; // calc-rust/src/prelude.rs // gen:0c9c3fe9a2cb
    pub fn _itow(value: i32, string: *mut u16, radix: i32) -> *mut u16; // cnt-rust/src/cabi/generated.rs // gen:6f82933e7b67
    pub fn acos(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:3ef33e3182dd
    pub fn asin(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:3cfaf5f9a6d3
    pub fn atan(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:0fd416a7f094
    pub fn atan2(y: f64, x: f64) -> f64; // atan2-rust/src/lib.rs // gen:fb3152175afe
    pub fn bsearch( key: *const c_void, base: *const c_void, nmemb: usize, size: usize, compar: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> i32>, ) -> *mut c_void; // evr-rust/src/prelude.rs // gen:e735ea7b3337
    pub fn calloc(arg1: ::core::ffi::c_uint, arg2: ::core::ffi::c_uint) -> *mut ::core::ffi::c_void; // msvcrt-sys/src/bindgen_i386.rs // gen:d3193c100ce5
    pub fn ceil(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:312c7ed869fa
    pub fn cos(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:dc973bb6d849
    pub fn exp(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:70e3d16f1ed2
    pub fn floor(x: f64) -> f64; // cnt-rust/src/cabi/math.rs // gen:76be2167a6a3
    pub fn fmod(x: f64, y: f64) -> f64; // calc-rust/src/prelude.rs // gen:7a321a50eda8
    pub fn free(p: *mut c_void); // activeds-rust/src/prelude.rs // gen:0ad441c3c230
    pub fn isalnum(c: i32) -> i32; // cmd-rust/src/prelude.rs // gen:e6acc01ed9c4
    pub fn log(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:09d82f3d19bb
    pub fn log10(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:9f652d43da42
    pub fn malloc(size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:86a212c6fd14
    pub fn pow(x: f64, y: f64) -> f64; // beepmidi-rust/src/prelude.rs // gen:8218403ae7c2
    pub fn realloc(p: *mut c_void, size: usize) -> *mut c_void; // activeds-rust/src/prelude.rs // gen:ce18447a16eb
    pub fn ros_dbg_log( cls: ::core::ffi::c_uint, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ... ) -> ::core::ffi::c_int; // winegdi-rust/src/types_i386.rs // gen:3291f684b033
    pub fn sin(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:bb7374f0a882
    pub fn sqrt(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:c7f92507f753
    #[link_name = "_snwprintf"]
    pub fn swprintf(s: *mut u16, n: usize, fmt: *const u16, ...) -> c_int; // credui-rust/src/prelude.rs // gen:1be472052f3d
    pub fn tan(x: f64) -> f64; // calc-rust/src/prelude.rs // gen:48662f9e6476
    pub fn towlower(c: u16) -> u16; // cleanmgr-rust/src/prelude.rs // gen:fc55c20856b2
    pub fn towupper(c: wint_t) -> wint_t; // at-rust/src/prelude.rs // gen:5ec8b0002df2
    pub fn wcscmp(a: *const u16, b: *const u16) -> c_int; // apphelp-rust/src/prelude.rs // gen:6f1e26b8a292
    pub fn wcscpy(dst: *mut u16, src: *const u16) -> *mut u16; // activeds-rust/src/prelude.rs // gen:13391f57321c
    pub fn wcsdup(s: *const u16) -> *mut u16; // mf-rust/src/prelude.rs // gen:ed586c0aebe1
    pub fn wcsicmp(a: *const u16, b: *const u16) -> c_int; // browser-rust/src/prelude.rs // gen:d9102022f7d3
    pub fn wcsncmp(a: *const u16, b: *const u16, n: usize) -> c_int; // apphelp-rust/src/prelude.rs // gen:12a747e973fa
    pub fn wcsnicmp(a: *const wchar_t, b: *const wchar_t, n: usize) -> c_int; // crt-shared-rust/src/prelude.rs // gen:1a5324f4d6fe
    pub fn wcsstr(haystack: LPCWSTR, needle: LPCWSTR) -> LPWSTR; // appwiz-rust/src/prelude.rs // gen:27e3f6f3f416
    pub fn wcstol(s: *const u16, endptr: *mut *mut u16, base: i32) -> i32; // cleanmgr-rust/src/prelude.rs // gen:023a9919fcb7
    pub fn wine_dbg_sprintf(format: *const ::core::ffi::c_char, ...) -> *const ::core::ffi::c_char; // winegdi-rust/src/types_i386.rs // gen:64f2d13938b7
}
extern "system" {
    pub fn CLSIDFromProgID(progid: LPCOLESTR, riid: LPCLSID) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:7325bee7cc77
    pub fn CoGetClassObject( rclsid: *const CLSID, dwClsContext: DWORD, pServerInfo: *mut COSERVERINFO, iid: *const IID, ppv: *mut LPVOID, ) -> HRESULT; // aclui-rust/src/types_i386.rs // gen:5b93887992d0
    pub fn CoTaskMemFree(ptr: LPVOID); // aclui-rust/src/types_i386.rs // gen:846a5162273d
    pub fn DisableThreadLibraryCalls(arg1: HMODULE) -> BOOL; // aclui-rust/src/types_i386.rs // gen:111127023c7f
    pub fn FileTimeToLocalFileTime(arg1: *const FILETIME, arg2: LPFILETIME) -> BOOL; // aclui-rust/src/types_i386.rs // gen:a287c77c8b41
    pub fn GetCurrentThreadId() -> DWORD; // aclui-rust/src/types_i386.rs // gen:b82f9257e472
    pub fn GetDateFormatW( arg1: LCID, arg2: DWORD, arg3: *const SYSTEMTIME, arg4: LPCWSTR, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:e5a81696b92f
    pub fn GetLocaleInfoW( Locale: LCID, LCType: LCTYPE, lpLCData: LPWSTR, cchData: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:89449470c118
    pub fn GetNumberFormatW( Locale: LCID, dwFlags: DWORD, lpValue: LPCWSTR, lpFormat: *const NUMBERFMTW, lpNumberStr: LPWSTR, cchNumber: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0b047346ac3c
    pub fn GetSystemTimeAsFileTime(arg1: LPFILETIME); // aclui-rust/src/types_i386.rs // gen:ee31e2d67b51
    pub fn GetTickCount() -> DWORD; // aclui-rust/src/types_i386.rs // gen:f624a448a1f6
    pub fn GetTimeFormatW( arg1: LCID, arg2: DWORD, arg3: *const SYSTEMTIME, arg4: LPCWSTR, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:86df0163d090
    pub fn GetTimeZoneInformation(arg1: LPTIME_ZONE_INFORMATION) -> DWORD; // aclui-rust/src/types_i386.rs // gen:69f9498952bb
    pub fn LoadRegTypeLib( arg1: *const GUID, arg2: WORD, arg3: WORD, arg4: LCID, arg5: *mut *mut ITypeLib, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ebb4b88a684c
    pub fn LoadStringW( hInstance: HINSTANCE, uID: UINT, lpBuffer: LPWSTR, cchBufferMax: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:cb1bdfb02278
    pub fn MultiByteToWideChar( arg1: UINT, arg2: DWORD, arg3: LPCSTR, arg4: ::core::ffi::c_int, arg5: LPWSTR, arg6: ::core::ffi::c_int, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:364345b52ec2
    pub fn SafeArrayAccessData( arg1: *mut SAFEARRAY, arg2: *mut *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:a317d39637f0
    pub fn SafeArrayCopy(arg1: *mut SAFEARRAY, arg2: *mut *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:3ead26379c97
    pub fn SafeArrayDestroy(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:4de9b7305497
    pub fn SafeArrayGetDim(arg1: *mut SAFEARRAY) -> UINT; // msctf-rust/src/types_i386.rs // gen:b863a6b798a6
    pub fn SafeArrayGetElement( arg1: *mut SAFEARRAY, arg2: *mut LONG, arg3: *mut ::core::ffi::c_void, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:932313bd6183
    pub fn SafeArrayGetLBound(arg1: *mut SAFEARRAY, arg2: UINT, arg3: *mut LONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:41abbb0c0670
    pub fn SafeArrayGetUBound(arg1: *mut SAFEARRAY, arg2: UINT, arg3: *mut LONG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:db5b48036143
    pub fn SafeArrayUnaccessData(arg1: *mut SAFEARRAY) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:ba1bb9061edb
    pub fn SysAllocString(arg1: *const OLECHAR) -> BSTR; // msctf-rust/src/types_i386.rs // gen:03b4c5b87ae3
    pub fn SysAllocStringLen(arg1: *const OLECHAR, ui: UINT) -> BSTR; // msctf-rust/src/types_i386.rs // gen:7656d3e73f6d
    pub fn SysFreeString(arg1: BSTR); // msctf-rust/src/types_i386.rs // gen:08ee99caa9e6
    pub fn SysStringLen(pbstr: BSTR) -> UINT; // msctf-rust/src/types_i386.rs // gen:3187d3f98618
    pub fn TlsAlloc() -> DWORD; // aclui-rust/src/types_i386.rs // gen:67961a36e037
    pub fn TlsFree(arg1: DWORD) -> BOOL; // aclui-rust/src/types_i386.rs // gen:c939accad583
    pub fn TlsGetValue(arg1: DWORD) -> PVOID; // aclui-rust/src/types_i386.rs // gen:b6c80b186b22
    pub fn TlsSetValue(arg1: DWORD, arg2: PVOID) -> BOOL; // aclui-rust/src/types_i386.rs // gen:3adc17cda88c
    pub fn TzSpecificLocalTimeToSystemTime( arg1: LPTIME_ZONE_INFORMATION, arg2: LPSYSTEMTIME, arg3: LPSYSTEMTIME, ) -> BOOL; // aclui-rust/src/types_i386.rs // gen:bcd15803edc6
    pub fn VarUdateFromDate(arg1: DATE, arg2: ULONG, arg3: *mut UDATE) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:18b857a8a8dd
    pub fn VariantChangeTypeEx( arg1: *mut VARIANTARG, arg2: *const VARIANTARG, arg3: LCID, arg4: USHORT, arg5: ::core::ffi::c_ushort, ) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:deaca2e35318
    pub fn VariantClear(arg1: *mut VARIANT) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:8c6dc22b6e59
    pub fn VariantCopy(arg1: *mut VARIANTARG, arg2: *const VARIANTARG) -> HRESULT; // msctf-rust/src/types_i386.rs // gen:2c505245827f
    pub fn VariantInit(arg1: *mut VARIANT); // msctf-rust/src/types_i386.rs // gen:fca98c79a4f1
    pub fn WideCharToMultiByte( arg1: UINT, arg2: DWORD, arg3: LPCWSTR, arg4: ::core::ffi::c_int, arg5: LPSTR, arg6: ::core::ffi::c_int, arg7: LPCSTR, arg8: LPBOOL, ) -> ::core::ffi::c_int; // desk-rust/src/types_i386.rs // gen:0e129f7cfff2
    pub fn lstrlenW(arg1: LPCWSTR) -> ::core::ffi::c_int; // aclui-rust/src/types_i386.rs // gen:244f3df56f54
}
// ==== end port resolve ====
pub use strsafe_rust::{RtlStringCbPrintfA, RtlStringCbPrintfW, RtlStringCchPrintfA, RtlStringCchPrintfExA, RtlStringCchPrintfExW, RtlStringCchPrintfW, RtlUnicodeStringPrintf, StringCbCatNW, StringCbCatW, StringCbCopyExW, StringCbCopyNExW, StringCbCopyNW, StringCbCopyW, StringCbLengthW, StringCbPrintfExW, StringCbPrintfW, StringCbVPrintfW, StringCchCatNW, StringCchCatW, StringCchCopyA, StringCchCopyExW, StringCchCopyNExW, StringCchCopyNW, StringCchCopyW, StringCchLengthA, StringCchLengthW, StringCchPrintfA, StringCchPrintfExA, StringCchPrintfExW, StringCchPrintfW, StringCchVPrintfA, StringCchVPrintfExA, StringCchVPrintfExW, StringCchVPrintfW};
pub use strsafe_rust::ntstrsafe::{RtlStringCatNWorkerW, RtlStringCatWorkerW, RtlStringCbCatNW, RtlStringCbCatW, RtlStringCbCopyNA, RtlStringCbCopyNW, RtlStringCbCopyW, RtlStringCchCatNW, RtlStringCchCatW, RtlStringCchCopyA, RtlStringCchCopyNW, RtlStringCchCopyW, RtlStringCopyNWorkerW, RtlStringCopyWorkerA, RtlStringCopyWorkerW, RtlStringLengthWorkerW};
pub use conutils_h::{AnsiText, Binary, CON_STREAM, CON_STREAM_MODE, CON_WRITE_FUNC, ConInitStdStreams, ConInitStdStreamsAndMode, ConMsgPrintf, ConMsgPuts, ConPrintf, ConPrintfV, ConPuts, ConResMsgPrintf, ConResMsgPrintfEx, ConResPrintf, ConResPrintfEx, ConResPrintfV, ConResPuts, ConResPutsEx, ConSetThreadUILanguage, ConStdStreamsSetCacheCodePage, ConStreamGetOSHandle, ConStreamInit, ConStreamInitEx, ConStreamSetCacheCodePage, ConStreamSetMode, ConStreamSetOSHandle, ConStreamWrite, ConWrite, INVALID_CP, K32LoadStringW, PCON_STREAM, StdErr, StdIn, StdOut, UTF16Text, UTF8Text, WideText, csStdErr, csStdIn, csStdOut};
pub use winelist_rust::{list_add_after, list_add_before, list_add_head, list_add_tail, list_count, list_empty, list_head, list_init, list_move_head, list_move_tail, list_next, list_prev, list_remove, list_tail};

// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const INT32_MIN: i32 = 0x80000000_u32 as i32; // clang, activex.c
pub const JS_E_ARRAYBUFFER_EXPECTED: HRESULT = 0x800A15E4_u32 as HRESULT; // clang, arraybuf.c
pub const JS_E_ARRAY_EXPECTED: HRESULT = 0x800A13A7_u32 as HRESULT; // clang, array.c
pub const JS_E_BOOLEAN_EXPECTED: HRESULT = 0x800A1392_u32 as HRESULT; // clang, bool.c
pub const JS_E_CANNOT_CREATE_FOR_NONEXTENSIBLE: HRESULT = 0x800A13B6_u32 as HRESULT; // clang, dispex.c
pub const JS_E_CANNOT_CREATE_OBJ: HRESULT = 0x800A01AD_u32 as HRESULT; // clang, activex.c
pub const JS_E_CYCLIC_PROTO_VALUE: HRESULT = 0x800A13B0_u32 as HRESULT; // clang, dispex.c
pub const JS_E_DATAVIEW_INVALID_ACCESS: HRESULT = 0x800A13E1_u32 as HRESULT; // clang, arraybuf.c
pub const JS_E_DATAVIEW_INVALID_OFFSET: HRESULT = 0x800A13E2_u32 as HRESULT; // clang, arraybuf.c
pub const JS_E_DATAVIEW_NO_ARGUMENT: HRESULT = 0x800A13E0_u32 as HRESULT; // clang, arraybuf.c
pub const JS_E_DATE_EXPECTED: HRESULT = 0x800A138E_u32 as HRESULT; // clang, date.c
pub const JS_E_DISABLED_CC: HRESULT = 0x800A0406_u32 as HRESULT; // clang, error.c
pub const JS_E_ENUMERATOR_EXPECTED: HRESULT = 0x800A1397_u32 as HRESULT; // clang, enumerator.c
pub const JS_E_EXCEPTION_THROWN: HRESULT = 0x800A139E_u32 as HRESULT; // clang, engine.c
pub const JS_E_EXPECTED_ASSIGN: HRESULT = 0x800A03F3_u32 as HRESULT; // clang, error.c
pub const JS_E_EXPECTED_AT: HRESULT = 0x800A0408_u32 as HRESULT; // clang, error.c
pub const JS_E_EXPECTED_CCEND: HRESULT = 0x800A0405_u32 as HRESULT; // clang, error.c
pub const JS_E_EXPECTED_IDENTIFIER: HRESULT = 0x800A03F2_u32 as HRESULT; // clang, error.c
pub const JS_E_FRACTION_DIGITS_OUT_OF_RANGE: HRESULT = 0x800A13A2_u32 as HRESULT; // clang, error.c
pub const JS_E_FUNCTION_EXPECTED: HRESULT = 0x800A138A_u32 as HRESULT; // clang, array.c
pub const JS_E_ILLEGAL_ASSIGN: HRESULT = 0x800A1390_u32 as HRESULT; // clang, compile.c
pub const JS_E_INVALIDARG: HRESULT = 0x800A0005_u32 as HRESULT; // clang, enumerator.c
pub const JS_E_INVALID_ACTION: HRESULT = 0x800A01BD_u32 as HRESULT; // clang, array.c
pub const JS_E_INVALID_BREAK: HRESULT = 0x800A03FB_u32 as HRESULT; // clang, compile.c
pub const JS_E_INVALID_CHAR: HRESULT = 0x800A03F6_u32 as HRESULT; // clang, error.c
pub const JS_E_INVALID_CONTINUE: HRESULT = 0x800A03FC_u32 as HRESULT; // clang, compile.c
pub const JS_E_INVALID_DELETE: HRESULT = 0x800A1394_u32 as HRESULT; // clang, compile.c
pub const JS_E_INVALID_LENGTH: HRESULT = 0x800A13A5_u32 as HRESULT; // clang, array.c
pub const JS_E_INVALID_PROPERTY: HRESULT = 0x800A01B6_u32 as HRESULT; // clang, array.c
pub const JS_E_INVALID_URI_CHAR: HRESULT = 0x800A13A0_u32 as HRESULT; // clang, error.c
pub const JS_E_INVALID_URI_CODING: HRESULT = 0x800A13A1_u32 as HRESULT; // clang, error.c
pub const JS_E_INVALID_WRITABLE_PROP_DESC: HRESULT = 0x800A13AC_u32 as HRESULT; // clang, error.c
pub const JS_E_JSCRIPT_EXPECTED: HRESULT = 0x800A1396_u32 as HRESULT; // clang, array.c
pub const JS_E_KEY_NOT_OBJECT: HRESULT = 0x800A13FD_u32 as HRESULT; // clang, error.c
pub const JS_E_LABEL_NOT_FOUND: HRESULT = 0x800A0402_u32 as HRESULT; // clang, compile.c
pub const JS_E_LABEL_REDEFINED: HRESULT = 0x800A0401_u32 as HRESULT; // clang, compile.c
pub const JS_E_MISPLACED_RETURN: HRESULT = 0x800A03FA_u32 as HRESULT; // clang, compile.c
pub const JS_E_MISSING_ARG: HRESULT = 0x800A01C1_u32 as HRESULT; // clang, date.c
pub const JS_E_MISSING_LBRACKET: HRESULT = 0x800A03ED_u32 as HRESULT; // clang, error.c
pub const JS_E_MISSING_RBRACKET: HRESULT = 0x800A03EE_u32 as HRESULT; // clang, error.c
pub const JS_E_MISSING_SEMICOLON: HRESULT = 0x800A03EC_u32 as HRESULT; // clang, error.c
pub const JS_E_NONCONFIGURABLE_REDEFINED: HRESULT = 0x800A13D6_u32 as HRESULT; // clang, dispex.c
pub const JS_E_NONWRITABLE_MODIFIED: HRESULT = 0x800A13D7_u32 as HRESULT; // clang, dispex.c
pub const JS_E_NOT_DATAVIEW: HRESULT = 0x800A13DF_u32 as HRESULT; // clang, arraybuf.c
pub const JS_E_NUMBER_EXPECTED: HRESULT = 0x800A1389_u32 as HRESULT; // clang, error.c
pub const JS_E_OBJECT_EXPECTED: HRESULT = 0x800A138F_u32 as HRESULT; // clang, engine.c
pub const JS_E_OBJECT_NONEXTENSIBLE: HRESULT = 0x800A13D5_u32 as HRESULT; // clang, dispex.c
pub const JS_E_OBJECT_NOT_COLLECTION: HRESULT = 0x800A01C3_u32 as HRESULT; // clang, enumerator.c
pub const JS_E_OBJECT_REQUIRED: HRESULT = 0x800A01A8_u32 as HRESULT; // clang, error.c
pub const JS_E_PRECISION_OUT_OF_RANGE: HRESULT = 0x800A13A3_u32 as HRESULT; // clang, error.c
pub const JS_E_PROP_DESC_MISMATCH: HRESULT = 0x800A1F00_u32 as HRESULT; // clang, error.c
pub const JS_E_REGEXP_EXPECTED: HRESULT = 0x800A1398_u32 as HRESULT; // clang, error.c
pub const JS_E_REGEXP_SYNTAX: HRESULT = 0x800A1399_u32 as HRESULT; // clang, error.c
pub const JS_E_STACK_OVERFLOW: HRESULT = 0x800A001C_u32 as HRESULT; // clang, engine.c
pub const JS_E_SUBSCRIPT_OUT_OF_RANGE: HRESULT = 0x800A0009_u32 as HRESULT; // clang, error.c
pub const JS_E_SYNTAX: HRESULT = 0x800A03EA_u32 as HRESULT; // clang, error.c
pub const JS_E_TO_PRIMITIVE: HRESULT = 0x800A0001_u32 as HRESULT; // clang, dispex.c
pub const JS_E_UNDEFINED_VARIABLE: HRESULT = 0x800A1391_u32 as HRESULT; // clang, engine.c
pub const JS_E_UNEXPECTED_QUANTIFIER: HRESULT = 0x800A139A_u32 as HRESULT; // clang, error.c
pub const JS_E_UNTERMINATED_STRING: HRESULT = 0x800A03F7_u32 as HRESULT; // clang, error.c
pub const JS_E_VBARRAY_EXPECTED: HRESULT = 0x800A1395_u32 as HRESULT; // clang, error.c
pub const JS_E_WRONG_THIS: HRESULT = 0x800A13FC_u32 as HRESULT; // clang, error.c
pub const M_E: f64 = 2.71828182845904523536; // clang, math.c
pub const M_LN10: f64 = 2.30258509299404568402; // clang, math.c
pub const M_LN2: f64 = 0.693147180559945309417; // clang, math.c
pub const M_LOG10E: f64 = 0.434294481903251827651; // clang, math.c
pub const M_LOG2E: f64 = 1.44269504088896340736; // clang, math.c
pub const M_PI: f64 = 3.14159265358979323846; // clang, math.c
pub const M_SQRT1_2: f64 = 0.707106781186547524401; // clang, math.c
pub const M_SQRT2: f64 = 1.41421356237309504880; // clang, math.c
pub const SP_CALLER_UNINITIALIZED: u32 = 0xFFFFFFFF; // clang, jscript.c
pub const VT_BOOL: i32 = 0xB; // clang, jsutils.c
pub const VT_BSTR: i32 = 8; // clang, jsutils.c
pub const VT_CY: i32 = 6; // clang, jsutils.c
pub const VT_DATE: i32 = 7; // clang, jsutils.c
pub const VT_DISPATCH: i32 = 9; // clang, dispex.c
pub const VT_EMPTY: i32 = 0; // clang, dispex.c
pub const VT_I1: i32 = 0x10; // clang, jsutils.c
pub const VT_I2: i32 = 2; // clang, jsutils.c
pub const VT_I4: i32 = 3; // clang, jscript.c
pub const VT_INT: i32 = 0x16; // clang, jsutils.c
pub const VT_NULL: i32 = 1; // clang, jsutils.c
pub const VT_R4: i32 = 4; // clang, jsutils.c
pub const VT_R8: i32 = 5; // clang, jsutils.c
pub const VT_UI1: i32 = 0x11; // clang, jsutils.c
pub const VT_UI2: i32 = 0x12; // clang, jsutils.c
pub const VT_UI4: i32 = 0x13; // clang, jsutils.c
pub const VT_UI8: i32 = 0x15; // clang, jsutils.c
pub const VT_UNKNOWN: i32 = 0xD; // clang, enumerator.c
// ==== end port facts ====

// ==== port local types: types the module's .c files define, laid out by c2rust (generated -- `rustconv port resolve`) ====
// BYTE: c2rust, regexp.c
pub type BYTE = ::core::ffi::c_uchar;
// JSPackedBool: c2rust, regexp.c
pub type JSPackedBool = BYTE;
// JScript: c2rust, jscript.c
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
mod __jscript_amd64_arm64 {
    use super::*;
    #[derive(Copy, Clone)]
    #[repr(C)]
    pub struct JScript {
        pub IActiveScript_iface: IActiveScript,
        pub IActiveScriptParse_iface: IActiveScriptParse64,
        pub IActiveScriptParseProcedure2_iface: IActiveScriptParseProcedure2_64,
        pub IActiveScriptProperty_iface: IActiveScriptProperty,
        pub IObjectSafety_iface: IObjectSafety,
        pub IVariantChangeType_iface: IVariantChangeType,
        pub IWineJScript_iface: IWineJScript,
        pub ref_: LONG,
        pub safeopt: DWORD,
        pub thread_data: *mut thread_data,
        pub ctx: *mut script_ctx_t,
        pub lcid: LCID,
        pub version: DWORD,
        pub html_mode: BOOL,
        pub is_encode: BOOL,
        pub is_initialized: BOOL,
        pub site: *mut IActiveScriptSite,
        pub persistent_code: list,
        pub queued_code: list,
    }
}
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub use __jscript_amd64_arm64::*;
#[cfg(any(target_arch = "x86"))]
mod __jscript_i386 {
    use super::*;
    #[derive(Copy, Clone)]
    #[repr(C)]
    pub struct JScript {
        pub IActiveScript_iface: IActiveScript,
        pub IActiveScriptParse_iface: IActiveScriptParse32,
        pub IActiveScriptParseProcedure2_iface: IActiveScriptParseProcedure2_32,
        pub IActiveScriptProperty_iface: IActiveScriptProperty,
        pub IObjectSafety_iface: IObjectSafety,
        pub IVariantChangeType_iface: IVariantChangeType,
        pub IWineJScript_iface: IWineJScript,
        pub ref_: LONG,
        pub safeopt: DWORD,
        pub thread_data: *mut thread_data,
        pub ctx: *mut script_ctx_t,
        pub lcid: LCID,
        pub version: DWORD,
        pub html_mode: BOOL,
        pub is_encode: BOOL,
        pub is_initialized: BOOL,
        pub site: *mut IActiveScriptSite,
        pub persistent_code: list,
        pub queued_code: list,
    }
}
#[cfg(any(target_arch = "x86"))]
pub use __jscript_i386::*;
// RECharSet: c2rust, regexp.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RECharSet {
    pub converted: JSPackedBool,
    pub sense: JSPackedBool,
    pub length: WORD,
    pub u: RECharSet__u,
}
// RECharSet__u: c2rust, regexp.c
#[derive(Copy, Clone)]
#[repr(C)]
pub union RECharSet__u {
    pub bits: *mut BYTE,
    pub src: RECharSet__u__src,
}
// RECharSet__u__src: c2rust, regexp.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RECharSet__u__src {
    pub startIndex: size_t,
    pub length: size_t,
}
// _cc_var_t: c2rust, lex.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _cc_var_t {
    pub val: ccval_t,
    pub next: *mut _cc_var_t,
    pub name_len: ::core::ffi::c_uint,
    pub name: [WCHAR; 0],
}
// _compiler_ctx_t: c2rust, compile.c
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
mod __compiler_ctx_t_amd64_arm64 {
    use super::*;
    #[derive(Copy, Clone)]
    #[repr(C)]
    pub struct _compiler_ctx_t {
        pub parser: *mut parser_ctx_t,
        pub code: *mut bytecode_t,
        pub from_eval: BOOL,
        pub code_off: ::core::ffi::c_uint,
        pub code_size: ::core::ffi::c_uint,
        pub labels: *mut ::core::ffi::c_uint,
        pub labels_size: ::core::ffi::c_uint,
        pub labels_cnt: ::core::ffi::c_uint,
        pub local_scopes: *mut C2RustUnnamed_21,
        pub local_scope_count: ::core::ffi::c_uint,
        pub local_scope_size: ::core::ffi::c_uint,
        pub stat_ctx: *mut statement_ctx_t,
        pub func: *mut function_code_t,
        pub loc: ::core::ffi::c_uint,
        pub func_head: *mut function_expression_t,
        pub func_tail: *mut function_expression_t,
        pub current_function_expr: *mut function_expression_t,
        pub heap: heap_pool_t,
    }
}
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub use __compiler_ctx_t_amd64_arm64::*;
#[cfg(any(target_arch = "x86"))]
mod __compiler_ctx_t_i386 {
    use super::*;
    #[derive(Copy, Clone)]
    #[repr(C)]
    pub struct _compiler_ctx_t {
        pub parser: *mut parser_ctx_t,
        pub code: *mut bytecode_t,
        pub from_eval: BOOL,
        pub code_off: ::core::ffi::c_uint,
        pub code_size: ::core::ffi::c_uint,
        pub labels: *mut ::core::ffi::c_uint,
        pub labels_size: ::core::ffi::c_uint,
        pub labels_cnt: ::core::ffi::c_uint,
        pub local_scopes: *mut C2RustUnnamed_21,
        pub local_scope_count: ::core::ffi::c_uint,
        pub local_scope_size: ::core::ffi::c_uint,
        pub stat_ctx: *mut statement_ctx_t,
        pub func: *mut function_code_t,
        pub loc: ::core::ffi::c_uint,
        pub func_head: *mut function_expression_t,
        pub func_tail: *mut function_expression_t,
        pub current_function_expr: *mut function_expression_t,
        pub heap: heap_pool_t,
    }
}
#[cfg(any(target_arch = "x86"))]
pub use __compiler_ctx_t_i386::*;
// _dispex_prop_t: c2rust, dispex.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _dispex_prop_t {
    pub name: *mut WCHAR,
    pub hash: ::core::ffi::c_uint,
    pub type_: prop_type_t,
    pub flags: DWORD,
    pub u: _dispex_prop_t__u,
    pub bucket_head: ::core::ffi::c_int,
    pub bucket_next: ::core::ffi::c_int,
}
// _dispex_prop_t__u: c2rust, dispex.c
#[derive(Copy, Clone)]
#[repr(C)]
pub union _dispex_prop_t__u {
    pub val: jsval_t,
    pub p: *const builtin_prop_t,
    pub ref_: DWORD,
    pub id: ::core::ffi::c_uint,
    pub accessor: _dispex_prop_t__u__accessor,
}
// _dispex_prop_t__u__accessor: c2rust, dispex.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _dispex_prop_t__u__accessor {
    pub getter: *mut jsdisp_t,
    pub setter: *mut jsdisp_t,
}
// _except_frame_t: c2rust, engine.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _except_frame_t {
    pub stack_top: ::core::ffi::c_uint,
    pub scope: *mut scope_chain_t,
    pub catch_off: ::core::ffi::c_uint,
    pub finally_off: ::core::ffi::c_uint,
    pub next: *mut except_frame_t,
}
// _statement_ctx_t: c2rust, compile.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _statement_ctx_t {
    pub stack_use: ::core::ffi::c_uint,
    pub using_scope: BOOL,
    pub using_except: BOOL,
    pub break_label: ::core::ffi::c_uint,
    pub continue_label: ::core::ffi::c_uint,
    pub labelled_stat: *const labelled_statement_t,
    pub scope_index: ::core::ffi::c_uint,
    pub block_scope: BOOL,
    pub scope_has_functions: BOOL,
    pub next: *mut _statement_ctx_t,
}
// compiler_ctx_t: c2rust, compile.c
pub type compiler_ctx_t = _compiler_ctx_t;
// function_local_t: c2rust, compile.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct function_local_t {
    pub entry: rb_entry,
    pub name: BSTR,
    pub ref_: ::core::ffi::c_int,
}
// gc_ctx: c2rust, dispex.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct gc_ctx {
    pub chunk: *mut gc_stack_chunk,
    pub next: *mut gc_stack_chunk,
    pub idx: ::core::ffi::c_uint,
}
// jsval_map_entry: c2rust, set.c
#[derive(Copy, Clone)]
#[repr(C)]
pub struct jsval_map_entry {
    pub entry: rb_entry,
    pub key: jsval_t,
    pub value: jsval_t,
    pub list_entry: list,
    pub ref_: ::core::ffi::c_uint,
    pub deleted: BOOL,
}
// statement_ctx_t: c2rust, compile.c
pub type statement_ctx_t = _statement_ctx_t;
// ==== end port local types ====

// ==== port externs: C functions declared outside the island -- c2rust signature, clang calling convention (generated -- `rustconv port resolve`) ====
extern "C" {
    pub fn parse_cc_expr(_: *mut parser_ctx_t) -> BOOL; // lex.c
    pub fn parser_release(_: *mut parser_ctx_t); // compile.c
    pub fn script_parse(
        _: *mut script_ctx_t,
        _: *mut _compiler_ctx_t,
        _: *mut _bytecode_t,
        _: *const WCHAR,
        _: BOOL,
        _: *mut *mut parser_ctx_t,
    ) -> HRESULT; // compile.c
    pub fn wcschr(_Str: *const wchar_t, _Ch: wchar_t) -> *mut ::core::ffi::c_ushort; // lex.c
}
extern "system" {
    pub fn SystemFunction036(_: PVOID, _: ULONG) -> BOOLEAN; // math.c
}
pub use crate::prelude::SystemFunction036 as RtlGenRandom; // sdk alias
pub use crate::types::IID_IInternetHostSecurityManager as SID_SInternetHostSecurityManager; // sdk alias
// ==== end port externs ====

// ==== port resolve: wine debug channels (generated) ====
#[repr(C)]
pub struct __wine_debug_channel { // wine/debug.h
    pub flags: ::core::ffi::c_uchar,
    pub name: [::core::ffi::c_char; 15],
}
pub static mut __wine_dbch_jscript: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x6a\x73\x63\x72\x69\x70\x74\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch_jscript_disas: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x6a\x73\x63\x72\x69\x70\x74\x5f\x64\x69\x73\x61\x73\x00\x00") },
};
pub static mut __wine_dbch_heap: __wine_debug_channel = __wine_debug_channel {
    flags: !0u8, // (unsigned char)~0
    name: unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"\x68\x65\x61\x70\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00") },
};
pub static mut __wine_dbch___default: *mut __wine_debug_channel =
    unsafe { &raw mut __wine_dbch_jscript };
// ==== end wine debug channels ====

// ==== port resolve: INITGUID storage (generated) ====
#[no_mangle]
pub static IID_IWineJSDispatch: GUID = GUID { Data1: 0xd359f2fe, Data2: 0x5531, Data3: 0x741b, Data4: [0xa4, 0x1a, 0x5c, 0xf9, 0x2e, 0xdc, 0x97, 0x1c] };
#[no_mangle]
pub static IID_IWineJSDispatchHost: GUID = GUID { Data1: 0xb1ebc544, Data2: 0x6644, Data3: 0x40c6, Data4: [0x97, 0xf6, 0xcc, 0xd9, 0xcc, 0x32, 0xbf, 0xba] };
#[no_mangle]
pub static IID_IWineJScript: GUID = GUID { Data1: 0xd359f2fe, Data2: 0x5531, Data3: 0x741b, Data4: [0xa4, 0x1a, 0x5c, 0xf9, 0x2e, 0xdc, 0x97, 0x1d] };
#[no_mangle]
pub static SID_GetCaller: GUID = GUID { Data1: 0x4717cc40, Data2: 0xbcb9, Data3: 0x11d0, Data4: [0x93, 0x36, 0x00, 0xa0, 0xc9, 0xd, 0xca, 0xa9] };
// ==== end INITGUID storage ====

// ==== port resolve: cross-TU definitions (generated) ====
pub use crate::jscript::arraybuf::C2RustUnnamed_19;
pub use crate::jscript::function::Function_value;
pub use crate::jscript::global::JSGlobal_eval;
pub use crate::jscript::regexp_h::alloc_match_state;
pub use crate::jscript::dispex::as_jsdisp;
pub use crate::jscript::global::builtin_eval;
pub use crate::jscript::dispex::builtin_set_const;
pub use crate::jscript::engine_h::bytecode_addref;
pub use crate::jscript::parser_h::ccval_bool;
pub use crate::jscript::parser_h::ccval_num;
pub use crate::jscript::jscript::create_ax_site;
pub use crate::jscript::function::create_builtin_constructor;
pub use crate::jscript::error::create_builtin_error;
pub use crate::jscript::function::create_builtin_function;
pub use crate::jscript::dispex::create_dispex;
pub use crate::jscript::jscript::create_jscript_object;
pub use crate::jscript::jscript::create_named_item_script_obj;
pub use crate::jscript::object::create_object;
pub use crate::jscript::jsregexp::create_regexp;
pub use crate::jscript::function::create_source_function;
pub use crate::jscript::jsstr::debugstr_jsstr;
pub use crate::jscript::jsutils::debugstr_jsval;
pub use crate::jscript::function::detach_arguments_object;
pub use crate::jscript::dispex::disp_call;
pub use crate::jscript::dispex::disp_call_name;
pub use crate::jscript::jscript_h::disp_call_value;
pub use crate::jscript::dispex::disp_delete;
pub use crate::jscript::dispex::disp_delete_name;
pub use crate::jscript::dispex::disp_propget;
pub use crate::jscript::dispex::disp_propput;
pub use crate::jscript::dispex::disp_propput_name;
pub use crate::jscript::jsutils::double_to_string;
pub use crate::jscript::jscript::enter_script;
pub use crate::jscript::jsstr::free_strings;
pub use crate::jscript::dispex::gc_process_linked_obj;
pub use crate::jscript::dispex::gc_process_linked_val;
pub use crate::jscript::dispex::gc_run;
pub use crate::jscript::dispex::gc_stack_chunk;
pub use crate::jscript::jsval_h::get_bool;
pub use crate::jscript::parser_h::get_ccbool;
pub use crate::jscript::dispex::get_host_dispatch;
pub use crate::jscript::jsval_h::get_number;
pub use crate::jscript::jsval_h::get_object;
pub use crate::jscript::jsval_h::get_string;
pub use crate::jscript::jsval_h::get_variant;
pub use crate::jscript::jsutils::heap_pool_alloc;
pub use crate::jscript::jsutils::heap_pool_clear;
pub use crate::jscript::jsutils::heap_pool_free;
pub use crate::jscript::jsutils::heap_pool_init;
pub use crate::jscript::jsutils::heap_pool_mark;
pub use crate::jscript::dispex::iface_to_jsdisp;
pub use crate::jscript::dispex::init_dispex;
pub use crate::jscript::dispex::init_dispex_from_constr;
pub use crate::jscript::jsstr::init_strings;
pub use crate::jscript::jsval_h::is_bool;
pub use crate::jscript::function::is_builtin_eval_func;
pub use crate::jscript::jscript_h::is_class;
pub use crate::jscript::jscript_h::is_digit;
pub use crate::jscript::jscript_h::is_int32;
pub use crate::jscript::jscript_h::is_jscript_error;
pub use crate::jscript::jsval_h::is_null;
pub use crate::jscript::jsval_h::is_null_disp;
pub use crate::jscript::jsval_h::is_number;
pub use crate::jscript::jsval_h::is_object_instance;
pub use crate::jscript::jsval_h::is_string;
pub use crate::jscript::jsval_h::is_undefined;
pub use crate::jscript::jsval_h::is_variant;
pub use crate::jscript::dispex::jsdisp_addref;
pub use crate::jscript::dispex::jsdisp_call;
pub use crate::jscript::dispex::jsdisp_call_name;
pub use crate::jscript::dispex::jsdisp_call_value;
pub use crate::jscript::dispex::jsdisp_change_prototype;
pub use crate::jscript::dispex::jsdisp_define_data_property;
pub use crate::jscript::dispex::jsdisp_define_property;
pub use crate::jscript::dispex::jsdisp_delete_idx;
pub use crate::jscript::dispex::jsdisp_freeze;
pub use crate::jscript::dispex::jsdisp_get_id;
pub use crate::jscript::dispex::jsdisp_get_idx;
pub use crate::jscript::dispex::jsdisp_get_idx_id;
pub use crate::jscript::dispex::jsdisp_get_own_property;
pub use crate::jscript::dispex::jsdisp_get_prop_name;
pub use crate::jscript::dispex::jsdisp_index_lookup;
pub use crate::jscript::dispex::jsdisp_is_frozen;
pub use crate::jscript::dispex::jsdisp_next_index;
pub use crate::jscript::dispex::jsdisp_next_prop;
pub use crate::jscript::dispex::jsdisp_propget;
pub use crate::jscript::dispex::jsdisp_propget_name;
pub use crate::jscript::dispex::jsdisp_propput;
pub use crate::jscript::dispex::jsdisp_propput_idx;
pub use crate::jscript::dispex::jsdisp_propput_name;
pub use crate::jscript::dispex::jsdisp_release;
pub use crate::jscript::jsstr_h::jsstr_addref;
pub use crate::jscript::jsstr_h::jsstr_alloc;
pub use crate::jscript::jsstr::jsstr_alloc_buf;
pub use crate::jscript::jsstr::jsstr_alloc_len;
pub use crate::jscript::jsstr_h::jsstr_as_heap;
pub use crate::jscript::jsstr_h::jsstr_as_inline;
pub use crate::jscript::jsstr_h::jsstr_as_rope;
pub use crate::jscript::jsstr::jsstr_cmp;
pub use crate::jscript::jsstr::jsstr_concat;
pub use crate::jscript::jsstr::jsstr_empty;
pub use crate::jscript::jsstr_h::jsstr_eq;
pub use crate::jscript::jsstr_h::jsstr_flatten;
pub use crate::jscript::jsstr_h::jsstr_flush;
pub use crate::jscript::jsstr_h::jsstr_is_heap;
pub use crate::jscript::jsstr_h::jsstr_is_inline;
pub use crate::jscript::jsstr_h::jsstr_is_rope;
pub use crate::jscript::jsstr_h::jsstr_length;
pub use crate::jscript::jsstr::jsstr_nan;
pub use crate::jscript::jsstr_h::jsstr_release;
pub use crate::jscript::jsstr_h::jsstr_substr;
pub use crate::jscript::jsstr_h::jsstr_tag;
pub use crate::jscript::jsstr::jsstr_undefined;
pub use crate::jscript::jsval_h::jsval_bool;
pub use crate::jscript::jsutils::jsval_copy;
pub use crate::jscript::jsval_h::jsval_disp;
pub use crate::jscript::jsval_h::jsval_null;
pub use crate::jscript::jsval_h::jsval_null_disp;
pub use crate::jscript::jsval_h::jsval_number;
pub use crate::jscript::jsval_h::jsval_obj;
pub use crate::jscript::jsutils::jsval_release;
pub use crate::jscript::engine::jsval_strict_equal;
pub use crate::jscript::jsval_h::jsval_string;
pub use crate::jscript::jsutils::jsval_to_variant;
pub use crate::jscript::jsval_h::jsval_type;
pub use crate::jscript::jsval_h::jsval_undefined;
pub use crate::jscript::jscript::leave_script;
pub use crate::jscript::number::localize_number;
pub use crate::jscript::jscript_h::lock_module;
pub use crate::jscript::engine::lookup_local;
pub use crate::jscript::jscript::lookup_named_item;
pub use crate::jscript::jscript_h::make_grfdex;
pub use crate::jscript::parser_h::parser_alloc;
pub use crate::jscript::dispex::prop_type_t;
pub use crate::jscript::regexp::regexp_destroy;
pub use crate::jscript::regexp::regexp_execute;
pub use crate::jscript::regexp::regexp_new;
pub use crate::jscript::jscript::release_named_item;
pub use crate::jscript::jscript::reset_ei;
pub use crate::jscript::engine_h::scope_addref;
pub use crate::jscript::engine_h::scope_release;
pub use crate::jscript::jscript_h::script_addref;
pub use crate::jscript::jscript::script_release;
pub use crate::jscript::error::set_error_location;
pub use crate::jscript::function::setup_arguments_object;
pub use crate::jscript::error::throw_error;
pub use crate::jscript::jsutils::to_boolean;
pub use crate::jscript::jscript_h::to_disp;
pub use crate::jscript::jscript_h::to_dispex;
pub use crate::jscript::jsutils::to_flat_string;
pub use crate::jscript::jsutils::to_int32;
pub use crate::jscript::jsutils::to_integer;
pub use crate::jscript::dispex::to_jsdisp;
pub use crate::jscript::jsutils::to_long;
pub use crate::jscript::jsutils::to_number;
pub use crate::jscript::jsutils::to_object;
pub use crate::jscript::jsutils::to_primitive;
pub use crate::jscript::jsutils::to_string;
pub use crate::jscript::jsutils::to_uint32;
pub use crate::jscript::jscript_h::unlock_module;
pub use crate::jscript::jsutils::variant_to_jsval;
// ==== end cross-TU definitions ====

// ==== port macros: SDK header macros, lowered from the preprocessor's own expansion (generated -- re-run `rustconv port macros`) ====
#[macro_export] macro_rules! HRESULT_CODE { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and($p0, 0xFFFFi32)) }; } // gen:1686272814c2
#[macro_export] macro_rules! HRESULT_FACILITY { ($p0:expr $(,)?) => { (::win32macros_rust::c_arith::c_and((::win32macros_rust::c_arith::c_shr($p0, 16i32)), 0x1FFFi32)) }; } // gen:5ca56fc6acab
#[macro_export] macro_rules! V_ARRAY { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.parray }; } // gen:3d65c5e7153c
#[macro_export] macro_rules! V_BOOL { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.boolVal }; } // gen:10deecc53a7c
#[macro_export] macro_rules! V_BSTR { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bstrVal }; } // gen:4066e24ecd24
#[macro_export] macro_rules! V_CY { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.cyVal }; } // gen:918785adf3b0
#[macro_export] macro_rules! V_DATE { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.date }; } // gen:60f8d64781fb
#[macro_export] macro_rules! V_DISPATCH { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pdispVal }; } // gen:6140ee7924c5
#[macro_export] macro_rules! V_I1 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.cVal }; } // gen:74fdc44e5de0
#[macro_export] macro_rules! V_I2 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.iVal }; } // gen:de2ee070a5e0
#[macro_export] macro_rules! V_I4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.lVal }; } // gen:2acba8bc60fa
#[macro_export] macro_rules! V_INT { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.intVal }; } // gen:4b109f160c4c
#[macro_export] macro_rules! V_R4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.fltVal }; } // gen:8d89520730d8
#[macro_export] macro_rules! V_R8 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.dblVal }; } // gen:ee78e50acb47
#[macro_export] macro_rules! V_UI1 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.bVal }; } // gen:d29b710e65a0
#[macro_export] macro_rules! V_UI2 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.uiVal }; } // gen:107b1969f865
#[macro_export] macro_rules! V_UI4 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.ulVal }; } // gen:419fb51bc82e
#[macro_export] macro_rules! V_UI8 { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.ullVal }; } // gen:58d84a6f4116
#[macro_export] macro_rules! V_UNKNOWN { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.punkVal }; } // gen:79ae51ee2046
#[macro_export] macro_rules! V_VARIANTREF { ($p0:expr $(,)?) => { (*$p0).n1.n2.n3.pvarVal }; } // gen:b322dad263ec
#[macro_export] macro_rules! V_VT { ($p0:expr $(,)?) => { (*$p0).n1.n2.vt }; } // gen:bb0eb6ad6416
#[macro_export] macro_rules! isfinite { ($p0:expr $(,)?) => { ((_finite((($p0) as double)) != 0) as c_int) }; } // gen:5c06c60b2e35
#[macro_export] macro_rules! isinf { ($p0:expr $(,)?) => { ((((((((_finite((($p0) as double))) as isize == 0) as c_int)) as isize) != 0) && ((((((_isnan((($p0) as double))) as isize == 0) as c_int)) as isize) != 0)) as c_int) }; } // gen:1a9fd1ff1fc3
#[macro_export] macro_rules! isnan { ($p0:expr $(,)?) => { ((_isnan((($p0) as double)) != 0) as c_int) }; } // gen:193e7c5b14af
#[macro_export] macro_rules! max { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 > $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:29bb71d79dfd
#[macro_export] macro_rules! min { ($p0:expr, $p1:expr $(,)?) => { (if ((($p0 < $p1) as c_int)) as isize != 0 { $p0 } else { $p1 }) }; } // gen:fb1d8a90940a
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = ((0x80040111u32) as HRESULT); // gen:1197fd83f980
pub const CLASS_E_NOAGGREGATION: HRESULT = ((0x80040110u32) as HRESULT); // gen:01676cfea511
pub const DISP_E_BADINDEX: HRESULT = ((0x8002000Bu32) as HRESULT); // gen:6eb8a8ce45bb
pub const DISP_E_EXCEPTION: HRESULT = ((0x80020009u32) as HRESULT); // gen:ea4562a712b6
pub const DISP_E_MEMBERNOTFOUND: HRESULT = ((0x80020003u32) as HRESULT); // gen:55554da60ac3
pub const DISP_E_UNKNOWNNAME: HRESULT = ((0x80020006u32) as HRESULT); // gen:73760490f905
pub const E_FAIL: HRESULT = ((0x80004005u32) as HRESULT); // gen:1275c1cb9e8d
pub const E_INVALIDARG: HRESULT = ((0x80070057u32) as HRESULT); // gen:cd8a52171603
pub const E_NOINTERFACE: HRESULT = ((0x80004002u32) as HRESULT); // gen:80daa5b2ffa6
pub const E_NOTIMPL: HRESULT = ((0x80004001u32) as HRESULT); // gen:cbf314acc21c
pub const E_OUTOFMEMORY: HRESULT = ((0x8007000Eu32) as HRESULT); // gen:98bee37aa995
pub const E_POINTER: HRESULT = ((0x80004003u32) as HRESULT); // gen:f72eeacc5d42
pub const E_UNEXPECTED: HRESULT = ((0x8000FFFFu32) as HRESULT); // gen:c1fe647c5e73
#[inline] // gen:96bca49e588b
pub unsafe fn IActiveScriptError_Release(This: *mut IActiveScriptError) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:91066cfce4cd
pub unsafe fn IActiveScriptSite_AddRef(This: *mut IActiveScriptSite) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:edce565a11c2
pub unsafe fn IActiveScriptSite_GetItemInfo(This: *mut IActiveScriptSite, pstrName: LPCOLESTR, dwReturnMask: DWORD, ppiunkItem: *mut *mut IUnknown, ppti: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetItemInfo.unwrap_unchecked())(This, pstrName, dwReturnMask, ppiunkItem, ppti) } // widl C wrapper
#[inline] // gen:7a52049b1b2b
pub unsafe fn IActiveScriptSite_GetLCID(This: *mut IActiveScriptSite, plcid: *mut LCID) -> HRESULT { ((*(*This).lpVtbl).GetLCID.unwrap_unchecked())(This, plcid) } // widl C wrapper
#[inline] // gen:fc2a75795541
pub unsafe fn IActiveScriptSite_OnEnterScript(This: *mut IActiveScriptSite) -> HRESULT { ((*(*This).lpVtbl).OnEnterScript.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:4c2e989ff603
pub unsafe fn IActiveScriptSite_OnLeaveScript(This: *mut IActiveScriptSite) -> HRESULT { ((*(*This).lpVtbl).OnLeaveScript.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:56834ff55eb5
pub unsafe fn IActiveScriptSite_OnScriptError(This: *mut IActiveScriptSite, pscripterror: *mut IActiveScriptError) -> HRESULT { ((*(*This).lpVtbl).OnScriptError.unwrap_unchecked())(This, pscripterror) } // widl C wrapper
#[inline] // gen:4dee80ad11ec
pub unsafe fn IActiveScriptSite_OnStateChange(This: *mut IActiveScriptSite, ssScriptState: SCRIPTSTATE) -> HRESULT { ((*(*This).lpVtbl).OnStateChange.unwrap_unchecked())(This, ssScriptState) } // widl C wrapper
#[inline] // gen:89e8ab6fc3c8
pub unsafe fn IActiveScriptSite_QueryInterface(This: *mut IActiveScriptSite, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:814e03ce7647
pub unsafe fn IActiveScriptSite_Release(This: *mut IActiveScriptSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:740b333563fc
pub unsafe fn IActiveScript_AddRef(This: *mut IActiveScript) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:2857ca7cbb47
pub unsafe fn IActiveScript_Close(This: *mut IActiveScript) -> HRESULT { ((*(*This).lpVtbl).Close.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:a8aa151fdfb5
pub unsafe fn IActiveScript_QueryInterface(This: *mut IActiveScript, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:66052458aa6b
pub unsafe fn IActiveScript_Release(This: *mut IActiveScript) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e92c56be54b7
pub unsafe fn IBindEventHandler_BindHandler(This: *mut IBindEventHandler, pstrEvent: LPCOLESTR, pdisp: *mut IDispatch) -> HRESULT { ((*(*This).lpVtbl).BindHandler.unwrap_unchecked())(This, pstrEvent, pdisp) } // widl C wrapper
#[inline] // gen:938dfea5a6b8
pub unsafe fn IBindEventHandler_Release(This: *mut IBindEventHandler) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:11144a400000
pub unsafe fn IClassFactoryEx_Release(This: *mut IClassFactoryEx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:753028696ce2
pub unsafe fn IClassFactory_CreateInstance(This: *mut IClassFactory, pUnkOuter: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).CreateInstance.unwrap_unchecked())(This, pUnkOuter, riid, ppvObject) } // widl C wrapper
#[inline] // gen:cadbabb17eeb
pub unsafe fn IClassFactory_QueryInterface(This: *mut IClassFactory, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:a00814214a93
pub unsafe fn IDispatchEx_DeleteMemberByDispID(This: *mut IDispatchEx, id: DISPID) -> HRESULT { ((*(*This).lpVtbl).DeleteMemberByDispID.unwrap_unchecked())(This, id) } // widl C wrapper
#[inline] // gen:f3203fcfbe86
pub unsafe fn IDispatchEx_DeleteMemberByName(This: *mut IDispatchEx, bstrName: BSTR, grfdex: DWORD) -> HRESULT { ((*(*This).lpVtbl).DeleteMemberByName.unwrap_unchecked())(This, bstrName, grfdex) } // widl C wrapper
#[inline] // gen:ce2e1583c751
pub unsafe fn IDispatchEx_GetDispID(This: *mut IDispatchEx, bstrName: BSTR, grfdex: DWORD, pid: *mut DISPID) -> HRESULT { ((*(*This).lpVtbl).GetDispID.unwrap_unchecked())(This, bstrName, grfdex, pid) } // widl C wrapper
#[inline] // gen:542cfe0cacbe
pub unsafe fn IDispatchEx_GetMemberName(This: *mut IDispatchEx, id: DISPID, pbstrName: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetMemberName.unwrap_unchecked())(This, id, pbstrName) } // widl C wrapper
#[inline] // gen:8f5731812f50
pub unsafe fn IDispatchEx_GetNextDispID(This: *mut IDispatchEx, grfdex: DWORD, id: DISPID, pid: *mut DISPID) -> HRESULT { ((*(*This).lpVtbl).GetNextDispID.unwrap_unchecked())(This, grfdex, id, pid) } // widl C wrapper
#[inline] // gen:c93bd308af8f
pub unsafe fn IDispatchEx_InvokeEx(This: *mut IDispatchEx, id: DISPID, lcid: LCID, wFlags: WORD, pdp: *mut DISPPARAMS, pvarRes: *mut VARIANT, pei: *mut EXCEPINFO, pspCaller: *mut IServiceProvider) -> HRESULT { ((*(*This).lpVtbl).InvokeEx.unwrap_unchecked())(This, id, lcid, wFlags, pdp, pvarRes, pei, pspCaller) } // widl C wrapper
#[inline] // gen:d15e7403d618
pub unsafe fn IDispatchEx_Release(This: *mut IDispatchEx) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:26419aa8cc16
pub unsafe fn IDispatch_AddRef(This: *mut IDispatch) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:56d170a628cb
pub unsafe fn IDispatch_GetIDsOfNames(This: *mut IDispatch, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, riid, rgszNames, cNames, lcid, rgDispId) } // widl C wrapper
#[inline] // gen:0e6599a31c2e
pub unsafe fn IDispatch_Invoke(This: *mut IDispatch, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:87dc4bda7a0f
pub unsafe fn IDispatch_QueryInterface(This: *mut IDispatch, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:2dd34cc31a72
pub unsafe fn IDispatch_Release(This: *mut IDispatch) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:1acdbf888797
pub unsafe fn IEnumVARIANT_Next(This: *mut IEnumVARIANT, celt: ULONG, rgVar: *mut VARIANT, pCeltFetched: *mut ULONG) -> HRESULT { ((*(*This).lpVtbl).Next.unwrap_unchecked())(This, celt, rgVar, pCeltFetched) } // widl C wrapper
#[inline] // gen:d2a9357e309b
pub unsafe fn IEnumVARIANT_Release(This: *mut IEnumVARIANT) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:82f5169c4c8a
pub unsafe fn IEnumVARIANT_Reset(This: *mut IEnumVARIANT) -> HRESULT { ((*(*This).lpVtbl).Reset.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f06278eb0a22
pub unsafe fn IInternetHostSecurityManager_ProcessUrlAction(This: *mut IInternetHostSecurityManager, dwAction: DWORD, pPolicy: *mut BYTE, cbPolicy: DWORD, pContext: *mut BYTE, cbContext: DWORD, dwFlags: DWORD, dwReserved: DWORD) -> HRESULT { ((*(*This).lpVtbl).ProcessUrlAction.unwrap_unchecked())(This, dwAction, pPolicy, cbPolicy, pContext, cbContext, dwFlags, dwReserved) } // widl C wrapper
#[inline] // gen:23bb9fe6cdc7
pub unsafe fn IInternetHostSecurityManager_QueryCustomPolicy(This: *mut IInternetHostSecurityManager, guidKey: *const GUID, ppPolicy: *mut *mut BYTE, pcbPolicy: *mut DWORD, pContext: *mut BYTE, cbContext: DWORD, dwReserved: DWORD) -> HRESULT { ((*(*This).lpVtbl).QueryCustomPolicy.unwrap_unchecked())(This, guidKey, ppPolicy, pcbPolicy, pContext, cbContext, dwReserved) } // widl C wrapper
#[inline] // gen:58a47796e89b
pub unsafe fn IInternetHostSecurityManager_Release(This: *mut IInternetHostSecurityManager) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:7373530985a5
pub unsafe fn IObjectIdentity_IsEqualObject(This: *mut IObjectIdentity, punk: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).IsEqualObject.unwrap_unchecked())(This, punk) } // widl C wrapper
#[inline] // gen:2a15cca34b2d
pub unsafe fn IObjectIdentity_Release(This: *mut IObjectIdentity) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:080577aa1ac2
pub unsafe fn IObjectWithSite_Release(This: *mut IObjectWithSite) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:e132732e6e0a
pub unsafe fn IObjectWithSite_SetSite(This: *mut IObjectWithSite, pUnkSite: *mut IUnknown) -> HRESULT { ((*(*This).lpVtbl).SetSite.unwrap_unchecked())(This, pUnkSite) } // widl C wrapper
#[inline] // gen:4df5a702748e
pub unsafe fn IServiceProvider_QueryInterface(This: *mut IServiceProvider, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:95899110c9d2
pub unsafe fn IServiceProvider_QueryService(This: *mut IServiceProvider, guidService: *const GUID, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryService.unwrap_unchecked())(This, guidService, riid, ppvObject) } // widl C wrapper
#[inline] // gen:8748b95f2e30
pub unsafe fn IServiceProvider_Release(This: *mut IServiceProvider) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:8fc9761de99c
pub unsafe fn ITypeComp_Bind(This: *mut ITypeComp, szName: LPOLESTR, lHashVal: ULONG, wFlags: WORD, ppTInfo: *mut *mut ITypeInfo, pDescKind: *mut DESCKIND, pBindPtr: *mut BINDPTR) -> HRESULT { ((*(*This).lpVtbl).Bind.unwrap_unchecked())(This, szName, lHashVal, wFlags, ppTInfo, pDescKind, pBindPtr) } // widl C wrapper
#[inline] // gen:12eb47ba7c68
pub unsafe fn ITypeComp_BindType(This: *mut ITypeComp, szName: LPOLESTR, lHashVal: ULONG, ppTInfo: *mut *mut ITypeInfo, ppTComp: *mut *mut ITypeComp) -> HRESULT { ((*(*This).lpVtbl).BindType.unwrap_unchecked())(This, szName, lHashVal, ppTInfo, ppTComp) } // widl C wrapper
#[inline] // gen:d97ed39fbd9e
pub unsafe fn ITypeComp_Release(This: *mut ITypeComp) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:3bd05b3f957e
pub unsafe fn ITypeInfo_AddRef(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:20a07bcf0d4b
pub unsafe fn ITypeInfo_AddressOfMember(This: *mut ITypeInfo, memid: MEMBERID, invKind: INVOKEKIND, ppv: *mut PVOID) -> HRESULT { ((*(*This).lpVtbl).AddressOfMember.unwrap_unchecked())(This, memid, invKind, ppv) } // widl C wrapper
#[inline] // gen:ea9f65a521e7
pub unsafe fn ITypeInfo_GetDllEntry(This: *mut ITypeInfo, memid: MEMBERID, invKind: INVOKEKIND, pBstrDllName: *mut BSTR, pBstrName: *mut BSTR, pwOrdinal: *mut WORD) -> HRESULT { ((*(*This).lpVtbl).GetDllEntry.unwrap_unchecked())(This, memid, invKind, pBstrDllName, pBstrName, pwOrdinal) } // widl C wrapper
#[inline] // gen:beaaa87989d4
pub unsafe fn ITypeInfo_GetDocumentation(This: *mut ITypeInfo, memid: MEMBERID, pBstrName: *mut BSTR, pBstrDocString: *mut BSTR, pdwHelpContext: *mut DWORD, pBstrHelpFile: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetDocumentation.unwrap_unchecked())(This, memid, pBstrName, pBstrDocString, pdwHelpContext, pBstrHelpFile) } // widl C wrapper
#[inline] // gen:cc9f6088a104
pub unsafe fn ITypeInfo_GetFuncDesc(This: *mut ITypeInfo, index: UINT, ppFuncDesc: *mut *mut FUNCDESC) -> HRESULT { ((*(*This).lpVtbl).GetFuncDesc.unwrap_unchecked())(This, index, ppFuncDesc) } // widl C wrapper
#[inline] // gen:93881e12eb8c
pub unsafe fn ITypeInfo_GetIDsOfNames(This: *mut ITypeInfo, rgszNames: *mut LPOLESTR, cNames: UINT, pMemId: *mut MEMBERID) -> HRESULT { ((*(*This).lpVtbl).GetIDsOfNames.unwrap_unchecked())(This, rgszNames, cNames, pMemId) } // widl C wrapper
#[inline] // gen:e16a9c2f938e
pub unsafe fn ITypeInfo_GetMops(This: *mut ITypeInfo, memid: MEMBERID, pBstrMops: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).GetMops.unwrap_unchecked())(This, memid, pBstrMops) } // widl C wrapper
#[inline] // gen:477c53219a8c
pub unsafe fn ITypeInfo_GetNames(This: *mut ITypeInfo, memid: MEMBERID, rgBstrNames: *mut BSTR, cMaxNames: UINT, pcNames: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).GetNames.unwrap_unchecked())(This, memid, rgBstrNames, cMaxNames, pcNames) } // widl C wrapper
#[inline] // gen:9bdcb1231f9a
pub unsafe fn ITypeInfo_GetTypeComp(This: *mut ITypeInfo, ppTComp: *mut *mut ITypeComp) -> HRESULT { ((*(*This).lpVtbl).GetTypeComp.unwrap_unchecked())(This, ppTComp) } // widl C wrapper
#[inline] // gen:c9a20f409f3c
pub unsafe fn ITypeInfo_GetVarDesc(This: *mut ITypeInfo, index: UINT, ppVarDesc: *mut *mut VARDESC) -> HRESULT { ((*(*This).lpVtbl).GetVarDesc.unwrap_unchecked())(This, index, ppVarDesc) } // widl C wrapper
#[inline] // gen:5f2092d45c2f
pub unsafe fn ITypeInfo_Invoke(This: *mut ITypeInfo, pvInstance: PVOID, memid: MEMBERID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT { ((*(*This).lpVtbl).Invoke.unwrap_unchecked())(This, pvInstance, memid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr) } // widl C wrapper
#[inline] // gen:1908b48eb3b0
pub unsafe fn ITypeInfo_QueryInterface(This: *mut ITypeInfo, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:6efeb03b8a4a
pub unsafe fn ITypeInfo_Release(This: *mut ITypeInfo) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:990088eb9f80
pub unsafe fn ITypeLib_GetTypeInfoOfGuid(This: *mut ITypeLib, guid: *const GUID, ppTinfo: *mut *mut ITypeInfo) -> HRESULT { ((*(*This).lpVtbl).GetTypeInfoOfGuid.unwrap_unchecked())(This, guid, ppTinfo) } // widl C wrapper
#[inline] // gen:dd27972783fa
pub unsafe fn ITypeLib_Release(This: *mut ITypeLib) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:6ad0b58c268c
pub unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:38acc17a31e7
pub unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: *const IID, ppvObject: *mut *mut ::core::ffi::c_void) -> HRESULT { ((*(*This).lpVtbl).QueryInterface.unwrap_unchecked())(This, riid, ppvObject) } // widl C wrapper
#[inline] // gen:aa234a85a98a
pub unsafe fn IUnknown_Release(This: *mut IUnknown) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:acd75a702bb4
pub unsafe fn IWineJSDispatchHost_AddRef(This: *mut IWineJSDispatchHost) -> ULONG { ((*(*This).lpVtbl).AddRef.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:fe812156bb9a
pub unsafe fn IWineJSDispatchHost_CallFunction(This: *mut IWineJSDispatchHost, id: DISPID, iid: UINT32, flags: DWORD, dp: *mut DISPPARAMS, ret: *mut VARIANT, ei: *mut EXCEPINFO, caller: *mut IServiceProvider) -> HRESULT { ((*(*This).lpVtbl).CallFunction.unwrap_unchecked())(This, id, iid, flags, dp, ret, ei, caller) } // widl C wrapper
#[inline] // gen:edb5abf79132
pub unsafe fn IWineJSDispatchHost_ConfigureProperty(This: *mut IWineJSDispatchHost, id: DISPID, flags: UINT32) -> HRESULT { ((*(*This).lpVtbl).ConfigureProperty.unwrap_unchecked())(This, id, flags) } // widl C wrapper
#[inline] // gen:ac6755b96e4f
pub unsafe fn IWineJSDispatchHost_Construct(This: *mut IWineJSDispatchHost, lcid: LCID, flags: DWORD, dp: *mut DISPPARAMS, ret: *mut VARIANT, ei: *mut EXCEPINFO, caller: *mut IServiceProvider) -> HRESULT { ((*(*This).lpVtbl).Construct.unwrap_unchecked())(This, lcid, flags, dp, ret, ei, caller) } // widl C wrapper
#[inline] // gen:dab2a7501509
pub unsafe fn IWineJSDispatchHost_DeleteProperty(This: *mut IWineJSDispatchHost, id: DISPID) -> HRESULT { ((*(*This).lpVtbl).DeleteProperty.unwrap_unchecked())(This, id) } // widl C wrapper
#[inline] // gen:209feff877db
pub unsafe fn IWineJSDispatchHost_GetJSDispatch(This: *mut IWineJSDispatchHost, ret: *mut *mut IWineJSDispatch) -> HRESULT { ((*(*This).lpVtbl).GetJSDispatch.unwrap_unchecked())(This, ret) } // widl C wrapper
#[inline] // gen:bae962ea3e68
pub unsafe fn IWineJSDispatchHost_GetOuterDispatch(This: *mut IWineJSDispatchHost, ret: *mut *mut IWineJSDispatchHost) -> HRESULT { ((*(*This).lpVtbl).GetOuterDispatch.unwrap_unchecked())(This, ret) } // widl C wrapper
#[inline] // gen:c87ecee94783
pub unsafe fn IWineJSDispatchHost_GetProperty(This: *mut IWineJSDispatchHost, id: DISPID, lcid: LCID, r: *mut VARIANT, ei: *mut EXCEPINFO, caller: *mut IServiceProvider) -> HRESULT { ((*(*This).lpVtbl).GetProperty.unwrap_unchecked())(This, id, lcid, r, ei, caller) } // widl C wrapper
#[inline] // gen:dc2d8670c15d
pub unsafe fn IWineJSDispatchHost_LookupProperty(This: *mut IWineJSDispatchHost, name: *const WCHAR, flags: DWORD, desc: *mut property_info) -> HRESULT { ((*(*This).lpVtbl).LookupProperty.unwrap_unchecked())(This, name, flags, desc) } // widl C wrapper
#[inline] // gen:9aaf80080aea
pub unsafe fn IWineJSDispatchHost_NextProperty(This: *mut IWineJSDispatchHost, id: DISPID, desc: *mut property_info) -> HRESULT { ((*(*This).lpVtbl).NextProperty.unwrap_unchecked())(This, id, desc) } // widl C wrapper
#[inline] // gen:681ae26617b2
pub unsafe fn IWineJSDispatchHost_Release(This: *mut IWineJSDispatchHost) -> ULONG { ((*(*This).lpVtbl).Release.unwrap_unchecked())(This) } // widl C wrapper
#[inline] // gen:f96600d963f7
pub unsafe fn IWineJSDispatchHost_SetProperty(This: *mut IWineJSDispatchHost, id: DISPID, lcid: LCID, v: *mut VARIANT, ei: *mut EXCEPINFO, caller: *mut IServiceProvider) -> HRESULT { ((*(*This).lpVtbl).SetProperty.unwrap_unchecked())(This, id, lcid, v, ei, caller) } // widl C wrapper
#[inline] // gen:a74aa32193de
pub unsafe fn IWineJSDispatchHost_ToString(This: *mut IWineJSDispatchHost, str_: *mut BSTR) -> HRESULT { ((*(*This).lpVtbl).ToString.unwrap_unchecked())(This, str_) } // widl C wrapper
#[inline] // gen:7df3c7a8dbf2
pub unsafe fn IWineJSDispatch_Free(This: *mut IWineJSDispatch) { ((*(*This).lpVtbl).Free.unwrap_unchecked())(This) } // widl C wrapper
pub const LOCALE_NEUTRAL: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x00) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:a7635abb06b7
pub const LOCALE_USER_DEFAULT: DWORD = ((((((((0x0) as USHORT)) as DWORD) << 16) | ((((((((((0x01) as USHORT)) as c_int) << 10) | ((((0x00) as USHORT)) as c_int))) as USHORT)) as DWORD))) as DWORD); // gen:2d64a44f0c5a
pub type REFCLSID = *const CLSID; // gen:4a91e3a9efb2
pub type REFGUID = *const GUID; // gen:4c78e76f64d6
pub type REFIID = *const IID; // gen:c79168ffaea6
pub const S_FALSE: HRESULT = ((1) as HRESULT); // gen:b1b8213e7dac
pub const S_OK: HRESULT = ((0) as HRESULT); // gen:9969a2c48b97
pub const TYPE_E_AMBIGUOUSNAME: HRESULT = ((0x8002802Cu32) as HRESULT); // gen:544c062815cd
pub const TYPE_E_BADMODULEKIND: HRESULT = ((0x800288BDu32) as HRESULT); // gen:4d09da7f0744
pub const TYPE_E_ELEMENTNOTFOUND: HRESULT = ((0x8002802Bu32) as HRESULT); // gen:2f00df1404e1
pub const TYPE_E_TYPEMISMATCH: HRESULT = ((0x80028CA0u32) as HRESULT); // gen:242f086f51b7
pub const VARIANT_FALSE: VARIANT_BOOL = 0x0usize as VARIANT_BOOL; // gen:80e3b4c527b0
pub const VARIANT_TRUE: VARIANT_BOOL = 0xffffusize as VARIANT_BOOL; // gen:80f078b25726
pub type wine_rb_entry = rb_entry; // gen:50fa556f323c
pub type wine_rb_tree = rb_tree; // gen:edcab44af885
pub use crate::{HRESULT_CODE, HRESULT_FACILITY, V_ARRAY, V_BOOL, V_BSTR, V_CY, V_DATE, V_DISPATCH, V_I1, V_I2, V_I4, V_INT, V_R4, V_R8, V_UI1, V_UI2, V_UI4, V_UI8, V_UNKNOWN, V_VARIANTREF, V_VT, isfinite, isinf, isnan, max, min};
// ==== end SDK header macros ====

// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
// dll/win32/jscript/regexp.c:331: #define GET_ARG(pc) ((WORD)(((pc)[0] << 8) | (pc)[1])) // gen:df0471b65651
#[allow(unused_macros)]
macro_rules! GET_ARG {
    ($pc:expr $(,)?) => {
        ((::win32macros_rust::c_arith::c_or((::win32macros_rust::c_arith::c_shl(((*$pc.cast::<u8>().add(0)) as u16), 8i32)), ((*$pc.cast::<u8>().add(1)) as u16)))) as WORD
    };
}
#[allow(unused_imports)]
pub(crate) use GET_ARG;
// dll/win32/jscript/regexp.c:89: #define JS7_ISDEC(c) ((((unsigned)(c)) - '0') <= 9) // gen:78d134de9a22
#[allow(unused_macros)]
macro_rules! JS7_ISDEC {
    ($c:expr $(,)?) => {
        ((($c) as u32).wrapping_sub(b'0' as u32) <= 9)
    };
}
#[allow(unused_imports)]
pub(crate) use JS7_ISDEC;
// dll/win32/jscript/regexp.c:90: #define JS7_UNDEC(c) ((c) - '0') // gen:51a1fc55f6af
#[allow(unused_macros)]
macro_rules! JS7_UNDEC {
    ($c:expr $(,)?) => {
        ((($c) as i32) - (b'0' as i32))
    };
}
#[allow(unused_imports)]
pub(crate) use JS7_UNDEC;
// dll/win32/jscript/regexp.c:48: #define JS_COUNT_OPERATION(a, b) do { } while(0) // gen:74985e4c374a
#[allow(unused_macros)]
macro_rules! JS_COUNT_OPERATION {
    ($a:expr, $b:expr $(,)?) => {{ }};
}
#[allow(unused_imports)]
pub(crate) use JS_COUNT_OPERATION;
// dll/win32/jscript/regexp.c:87: #define JS_ISWORD(c) ((c) < 128 && (isalnum(c) || (c) == '_')) // gen:82d524162e64
#[allow(unused_macros)]
macro_rules! JS_ISWORD {
    ($c:expr $(,)?) => {
        ((($c) as i32) < 128 && (isalnum(($c) as i32) != 0 || (($c) as i32) == (b'_' as i32)))
    };
}
#[allow(unused_imports)]
pub(crate) use JS_ISWORD;
// dll/win32/jscript/regexp.c:46: #define JS_ReportErrorNumber(a, b, c, d) throw_error((a), E_FAIL, L"") // gen:e32a1d6f8f38
#[allow(unused_macros)]
macro_rules! JS_ReportErrorNumber {
    ($a:expr, $b:expr, $c:expr, $d:expr $(,)?) => {
        (throw_error(($a), E_FAIL, wide_bytes!(b"\0\0")))
    };
}
#[allow(unused_imports)]
pub(crate) use JS_ReportErrorNumber;
// dll/win32/jscript/regexp.c:450: #define JUMP_OFFSET_HI(off) ((jsbytecode)((off) >> 8)) // gen:942386c18d35
#[allow(unused_macros)]
macro_rules! JUMP_OFFSET_HI {
    ($off:expr $(,)?) => {
        ((::win32macros_rust::c_arith::c_shr(($off), 8i32)) as jsbytecode)
    };
}
#[allow(unused_imports)]
pub(crate) use JUMP_OFFSET_HI;
// dll/win32/jscript/regexp.c:451: #define JUMP_OFFSET_LO(off) ((jsbytecode)(off)) // gen:051cd2200e58
#[allow(unused_macros)]
macro_rules! JUMP_OFFSET_LO {
    ($off:expr $(,)?) => {
        (($off) as jsbytecode)
    };
}
#[allow(unused_imports)]
pub(crate) use JUMP_OFFSET_LO;
// dll/win32/jscript/regexp.c:82: #define RE_IS_LETTER(c) (((c >= 'A') && (c <= 'Z')) || ((c >= 'a') && (c <= 'z')) ) // gen:37e53efc6e25
#[allow(unused_macros)]
macro_rules! RE_IS_LETTER {
    ($c:expr $(,)?) => {
        (((($c) as i32) >= (b'A' as i32) && (($c) as i32) <= (b'Z' as i32))
            || ((($c) as i32) >= (b'a' as i32) && (($c) as i32) <= (b'z' as i32)))
    };
}
#[allow(unused_imports)]
pub(crate) use RE_IS_LETTER;
// dll/win32/jscript/regexp.c:84: #define RE_IS_LINE_TERM(c) ((c == '\n') || (c == '\r') || (c == LINE_SEPARATOR) || (c == PARA_SEPARATOR)) // gen:ab426d8c0767
#[allow(unused_macros)]
macro_rules! RE_IS_LINE_TERM {
    ($c:expr $(,)?) => {
        ((($c) as i32) == ('\n' as i32)
            || (($c) as i32) == ('\r' as i32)
            || (($c) as i32) == (LINE_SEPARATOR as i32)
            || (($c) as i32) == (PARA_SEPARATOR as i32))
    };
}
#[allow(unused_imports)]
pub(crate) use RE_IS_LINE_TERM;
// dll/win32/jscript/regexp.c:44: #define ReportRegExpError(a, b, c) throw_error((a)->context, E_FAIL, L"") // gen:91a82b90ad52
#[allow(unused_macros)]
macro_rules! ReportRegExpError {
    ($a:expr, $b:expr, $c:expr $(,)?) => {
        (throw_error((*$a).context, E_FAIL, wide_bytes!(b"\0\0")))
    };
}
#[allow(unused_imports)]
pub(crate) use ReportRegExpError;
// dll/win32/jscript/regexp.c:45: #define ReportRegExpErrorHelper(a, b, c, d) throw_error((a)->context, E_FAIL, L"") // gen:c335742cd5ef
#[allow(unused_macros)]
macro_rules! ReportRegExpErrorHelper {
    ($a:expr, $b:expr, $c:expr, $d:expr $(,)?) => {
        (throw_error((*$a).context, E_FAIL, wide_bytes!(b"\0\0")))
    };
}
#[allow(unused_imports)]
pub(crate) use ReportRegExpErrorHelper;
// dll/win32/jscript/regexp.c:332: #define SET_ARG(pc, arg) ((pc)[0] = (jsbytecode) ((arg) >> 8), (pc)[1] = (jsbytecode) (arg)) // gen:d63798062bd8
#[allow(unused_macros)]
macro_rules! SET_ARG {
    ($pc:expr, $arg:expr $(,)?) => {
        {
            *$pc.cast::<u8>().add(0) = (::win32macros_rust::c_arith::c_shr(($arg), 8i32)) as jsbytecode;
            *$pc.cast::<u8>().add(1) = ($arg) as jsbytecode;
        }
    };
}
#[allow(unused_imports)]
pub(crate) use SET_ARG;
// ==== end port macros ====
