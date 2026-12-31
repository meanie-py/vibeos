//! RTL Bitmap Functions — Rust implementation.
//!
//! Replaces `sdk/lib/rtl/bitmap.c` (957 lines). Platform-independent: builds
//! for i386, amd64, and arm64 identically.
//!
//! - `ops.rs`: Core bitmap operations on `&[u32]` slices (testable, Kani-verifiable)
//! - `lib.rs`: FFI entry points matching the C ABI

#![cfg_attr(not(any(test, kani)), no_std)]
#![allow(unexpected_cfgs)]

pub mod ops;
pub mod ops64;

/// RTL_BITMAP layout (matches `sdk/include/xdk/rtltypes.h`).
/// On i386: 8 bytes (4 + 4). On amd64/arm64: 16 bytes (4 + padding + 8).
#[repr(C)]
struct RtlBitmap {
    size_of_bitmap: u32,
    buffer: *mut u32,
}

/// RTL_BITMAP_RUN layout.
#[repr(C)]
struct RtlBitmapRun {
    starting_index: u32,
    number_of_bits: u32,
}

/// Convert raw RTL_BITMAP pointer to a Rust slice.
/// The caller guarantees the bitmap is valid for the duration of the call.
#[cfg(not(any(test, kani)))]
unsafe fn bitmap_slice(header: *const RtlBitmap) -> (&'static [u32], u32) {
    let h = unsafe { &*header };
    let words = h.size_of_bitmap.div_ceil(32) as usize;
    let buf = unsafe { core::slice::from_raw_parts(h.buffer, words) };
    (buf, h.size_of_bitmap)
}

#[cfg(not(any(test, kani)))]
unsafe fn bitmap_slice_mut(header: *mut RtlBitmap) -> (&'static mut [u32], u32) {
    let h = unsafe { &*header };
    let words = h.size_of_bitmap.div_ceil(32) as usize;
    let buf = unsafe { core::slice::from_raw_parts_mut(h.buffer, words) };
    (buf, h.size_of_bitmap)
}

/// The words that hold `count` bits from `start`, and `start`'s position in the first of them.
///
/// Set, clear and test go by the bits they are asked for, not by `SizeOfBitMap`: the C only
/// asserts that they lie inside, and on Windows 11 a call past the stated size works as long as
/// the memory is there. Exactly these words are touched, and none for no bits.
#[cfg(not(any(test, kani)))]
unsafe fn bits_mut(header: *const RtlBitmap, start: u32, count: u32) -> (&'static mut [u32], u32) {
    let (first, words, bit) = ops::window(start as u64, count as u64, 32);
    if words == 0 {
        return (&mut [], 0);
    }
    let at = unsafe { (*header).buffer }.wrapping_add(first);
    (unsafe { core::slice::from_raw_parts_mut(at, words) }, bit as u32)
}

// ============================================================================
// FFI entry points — #[no_mangle] extern "C" matching bitmap.c signatures
// ============================================================================

#[cfg(not(any(test, kani)))]
mod ffi {
    use super::*;

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindMostSignificantBit(value: u64) -> i8 {
        ops::find_most_significant_bit(value)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindLeastSignificantBit(value: u64) -> i8 {
        ops::find_least_significant_bit(value)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlInitializeBitMap(
        header: *mut RtlBitmap,
        buffer: *mut u32,
        size: u32,
    ) {
        let h = unsafe { &mut *header };
        h.size_of_bitmap = size;
        h.buffer = buffer;
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlClearAllBits(header: *mut RtlBitmap) {
        let (buf, size) = unsafe { bitmap_slice_mut(header) };
        ops::clear_all(buf, size);
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlSetAllBits(header: *mut RtlBitmap) {
        let (buf, size) = unsafe { bitmap_slice_mut(header) };
        ops::set_all(buf, size);
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlClearBit(header: *mut RtlBitmap, bit: u32) {
        let (buf, bit) = unsafe { bits_mut(header, bit, 1) };
        ops::clear_bit(buf, bit);
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlSetBit(header: *mut RtlBitmap, bit: u32) {
        let (buf, bit) = unsafe { bits_mut(header, bit, 1) };
        ops::set_bit(buf, bit);
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlTestBit(header: *const RtlBitmap, bit: u32) -> u8 {
        let (first, _, bit) = ops::window(bit as u64, 1, 32);
        let word = unsafe { *(*header).buffer.wrapping_add(first) };
        ops::test_bit(&[word], bit as u32) as u8
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlClearBits(header: *mut RtlBitmap, start: u32, count: u32) {
        let (buf, start) = unsafe { bits_mut(header, start, count) };
        ops::clear_bits(buf, start, count);
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlSetBits(header: *mut RtlBitmap, start: u32, count: u32) {
        let (buf, start) = unsafe { bits_mut(header, start, count) };
        ops::set_bits(buf, start, count);
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlAreBitsClear(
        header: *const RtlBitmap,
        start: u32,
        length: u32,
    ) -> u8 {
        let (buf, size) = unsafe { bitmap_slice(header) };
        ops::are_bits_clear(buf, size, start, length) as u8
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlAreBitsSet(
        header: *const RtlBitmap,
        start: u32,
        length: u32,
    ) -> u8 {
        let (buf, size) = unsafe { bitmap_slice(header) };
        ops::are_bits_set(buf, size, start, length) as u8
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlNumberOfSetBits(header: *const RtlBitmap) -> u32 {
        let (buf, size) = unsafe { bitmap_slice(header) };
        ops::number_of_set_bits(buf, size)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlNumberOfClearBits(header: *const RtlBitmap) -> u32 {
        let (buf, size) = unsafe { bitmap_slice(header) };
        ops::number_of_clear_bits(buf, size)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindClearBits(
        header: *const RtlBitmap,
        number_to_find: u32,
        hint: u32,
    ) -> u32 {
        if header.is_null() {
            return 0xFFFF_FFFF;
        }
        let (buf, size) = unsafe { bitmap_slice(header) };
        ops::find_clear_bits(buf, size, number_to_find, hint)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindSetBits(
        header: *const RtlBitmap,
        number_to_find: u32,
        hint: u32,
    ) -> u32 {
        if header.is_null() {
            return 0xFFFF_FFFF;
        }
        let (buf, size) = unsafe { bitmap_slice(header) };
        ops::find_set_bits(buf, size, number_to_find, hint)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindClearBitsAndSet(
        header: *mut RtlBitmap,
        number_to_find: u32,
        hint: u32,
    ) -> u32 {
        let (buf, size) = unsafe { bitmap_slice_mut(header) };
        ops::find_clear_bits_and_set(buf, size, number_to_find, hint)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindSetBitsAndClear(
        header: *mut RtlBitmap,
        number_to_find: u32,
        hint: u32,
    ) -> u32 {
        let (buf, size) = unsafe { bitmap_slice_mut(header) };
        ops::find_set_bits_and_clear(buf, size, number_to_find, hint)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindNextForwardRunClear(
        header: *const RtlBitmap,
        from: u32,
        starting_index: *mut u32,
    ) -> u32 {
        let (buf, size) = unsafe { bitmap_slice(header) };
        let (start, len) = ops::find_next_forward_run_clear(buf, size, from);
        unsafe { *starting_index = start };
        len
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindNextForwardRunSet(
        header: *const RtlBitmap,
        from: u32,
        starting_index: *mut u32,
    ) -> u32 {
        let (buf, size) = unsafe { bitmap_slice(header) };
        let (start, len) = ops::find_next_forward_run_set(buf, size, from);
        unsafe { *starting_index = start };
        len
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindFirstRunClear(
        header: *const RtlBitmap,
        starting_index: *mut u32,
    ) -> u32 {
        let (buf, size) = unsafe { bitmap_slice(header) };
        let (start, len) = ops::find_first_run_clear(buf, size);
        unsafe { *starting_index = start };
        len
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindLastBackwardRunClear(
        header: *const RtlBitmap,
        from: u32,
        starting_index: *mut u32,
    ) -> u32 {
        let (buf, size) = unsafe { bitmap_slice(header) };
        let (start, len) = ops::find_last_backward_run_clear(buf, size, from);
        unsafe { *starting_index = start };
        len
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindClearRuns(
        header: *const RtlBitmap,
        run_array: *mut RtlBitmapRun,
        array_size: u32,
        locate_longest: u8,
    ) -> u32 {
        let (buf, size) = unsafe { bitmap_slice(header) };
        // Create a temporary runs buffer (on stack, max reasonable size)
        let array_size = array_size as usize;
        // Use the raw pointer to write results directly
        let mut runs_buf: [_; 64] = [(0u32, 0u32); 64];
        let use_size = array_size.min(64);
        let count = ops::find_clear_runs(buf, size, &mut runs_buf[..use_size], locate_longest != 0);
        // Copy results to the C array
        for i in 0..count as usize {
            let entry = unsafe { &mut *run_array.add(i) };
            entry.starting_index = runs_buf[i].0;
            entry.number_of_bits = runs_buf[i].1;
        }
        count
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindLongestRunClear(
        header: *const RtlBitmap,
        starting_index: *mut u32,
    ) -> u32 {
        let (buf, size) = unsafe { bitmap_slice(header) };
        let (start, len) = ops::find_longest_run_clear(buf, size);
        unsafe { *starting_index = start };
        len
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindLongestRunSet(
        header: *const RtlBitmap,
        starting_index: *mut u32,
    ) -> u32 {
        let (buf, size) = unsafe { bitmap_slice(header) };
        let (start, len) = ops::find_longest_run_set(buf, size);
        unsafe { *starting_index = start };
        len
    }
}

// ============================================================================
// RTL_BITMAP64 FFI — amd64-only (bitmap64.c is in the amd64 SOURCE list;
// `RTL_BITMAP64`/`RTL_BITMAP_RUN64` are 64-bit word + 64-bit index,
// `BITMAP_INDEX = ULONG64`). These mirror bitmap.c compiled with
// USE_RTL_BITMAP64. There are no in-tree callers/prototypes (dead but
// preserved for link/ABI parity when bitmap64.c is commented out).
// ============================================================================

/// `RTL_BITMAP64` (sdk/lib/rtl/rtlp.h) — `{ ULONG64 SizeOfBitMap;
/// PULONG64 Buffer; }`, 16 bytes.
#[cfg(all(not(any(test, kani)), target_arch = "x86_64"))]
#[repr(C)]
struct RtlBitmap64 {
    size_of_bitmap: u64,
    buffer: *mut u64,
}

/// `RTL_BITMAP_RUN64` — `{ ULONG64 StartingIndex; ULONG64
/// NumberOfBits; }`.
#[cfg(all(not(any(test, kani)), target_arch = "x86_64"))]
#[repr(C)]
struct RtlBitmapRun64 {
    starting_index: u64,
    number_of_bits: u64,
}

#[cfg(all(not(any(test, kani)), target_arch = "x86_64"))]
unsafe fn bm64(header: *const RtlBitmap64) -> (&'static [u64], u64) {
    let h = unsafe { &*header };
    let words = h.size_of_bitmap.div_ceil(64) as usize;
    (unsafe { core::slice::from_raw_parts(h.buffer, words) }, h.size_of_bitmap)
}

#[cfg(all(not(any(test, kani)), target_arch = "x86_64"))]
unsafe fn bm64_mut(header: *mut RtlBitmap64) -> (&'static mut [u64], u64) {
    let h = unsafe { &*header };
    let words = h.size_of_bitmap.div_ceil(64) as usize;
    (unsafe { core::slice::from_raw_parts_mut(h.buffer, words) }, h.size_of_bitmap)
}

/// As `bits_mut`.
#[cfg(all(not(any(test, kani)), target_arch = "x86_64"))]
unsafe fn bits64_mut(header: *const RtlBitmap64, start: u64, count: u64) -> (&'static mut [u64], u64) {
    let (first, words, bit) = ops::window(start, count, 64);
    if words == 0 {
        return (&mut [], 0);
    }
    let at = unsafe { (*header).buffer }.wrapping_add(first);
    (unsafe { core::slice::from_raw_parts_mut(at, words) }, bit)
}

#[cfg(all(not(any(test, kani)), target_arch = "x86_64"))]
mod ffi64 {
    use super::*;

    #[no_mangle]
    pub unsafe extern "system" fn RtlInitializeBitMap64(
        header: *mut RtlBitmap64,
        buffer: *mut u64,
        size: u32,
    ) {
        let h = unsafe { &mut *header };
        h.size_of_bitmap = size as u64;
        h.buffer = buffer;
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlClearAllBits64(header: *mut RtlBitmap64) {
        let (buf, size) = unsafe { bm64_mut(header) };
        ops64::clear_all(buf, size);
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlSetAllBits64(header: *mut RtlBitmap64) {
        let (buf, size) = unsafe { bm64_mut(header) };
        ops64::set_all(buf, size);
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlClearBit64(header: *mut RtlBitmap64, bit: u64) {
        let (buf, bit) = unsafe { bits64_mut(header, bit, 1) };
        ops64::clear_bit(buf, bit);
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlSetBit64(header: *mut RtlBitmap64, bit: u64) {
        let (buf, bit) = unsafe { bits64_mut(header, bit, 1) };
        ops64::set_bit(buf, bit);
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlTestBit64(header: *const RtlBitmap64, bit: u64) -> u8 {
        let (first, _, bit) = ops::window(bit, 1, 64);
        let word = unsafe { *(*header).buffer.wrapping_add(first) };
        ops64::test_bit(&[word], bit) as u8
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlClearBits64(
        header: *mut RtlBitmap64,
        start: u64,
        count: u64,
    ) {
        let (buf, start) = unsafe { bits64_mut(header, start, count) };
        ops64::clear_bits(buf, start, count);
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlSetBits64(
        header: *mut RtlBitmap64,
        start: u64,
        count: u64,
    ) {
        let (buf, start) = unsafe { bits64_mut(header, start, count) };
        ops64::set_bits(buf, start, count);
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlAreBitsClear64(
        header: *const RtlBitmap64,
        start: u64,
        length: u64,
    ) -> u8 {
        let (buf, size) = unsafe { bm64(header) };
        ops64::are_bits_clear(buf, size, start, length) as u8
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlAreBitsSet64(
        header: *const RtlBitmap64,
        start: u64,
        length: u64,
    ) -> u8 {
        let (buf, size) = unsafe { bm64(header) };
        ops64::are_bits_set(buf, size, start, length) as u8
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlNumberOfSetBits64(header: *const RtlBitmap64) -> u64 {
        let (buf, size) = unsafe { bm64(header) };
        ops64::number_of_set_bits(buf, size)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlNumberOfClearBits64(header: *const RtlBitmap64) -> u64 {
        let (buf, size) = unsafe { bm64(header) };
        ops64::number_of_clear_bits(buf, size)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindClearBits64(
        header: *const RtlBitmap64,
        number_to_find: u64,
        hint: u64,
    ) -> u64 {
        if header.is_null() {
            return 0xFFFF_FFFF_FFFF_FFFF;
        }
        let (buf, size) = unsafe { bm64(header) };
        ops64::find_clear_bits(buf, size, number_to_find, hint)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindSetBits64(
        header: *const RtlBitmap64,
        number_to_find: u64,
        hint: u64,
    ) -> u64 {
        if header.is_null() {
            return 0xFFFF_FFFF_FFFF_FFFF;
        }
        let (buf, size) = unsafe { bm64(header) };
        ops64::find_set_bits(buf, size, number_to_find, hint)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindClearBitsAndSet64(
        header: *mut RtlBitmap64,
        number_to_find: u64,
        hint: u64,
    ) -> u64 {
        let (buf, size) = unsafe { bm64_mut(header) };
        ops64::find_clear_bits_and_set(buf, size, number_to_find, hint)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindSetBitsAndClear64(
        header: *mut RtlBitmap64,
        number_to_find: u64,
        hint: u64,
    ) -> u64 {
        let (buf, size) = unsafe { bm64_mut(header) };
        ops64::find_set_bits_and_clear(buf, size, number_to_find, hint)
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindNextForwardRunClear64(
        header: *const RtlBitmap64,
        from: u64,
        starting_index: *mut u64,
    ) -> u64 {
        let (buf, size) = unsafe { bm64(header) };
        let (start, len) = ops64::find_next_forward_run_clear(buf, size, from);
        unsafe { *starting_index = start };
        len
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindNextForwardRunSet64(
        header: *const RtlBitmap64,
        from: u64,
        starting_index: *mut u64,
    ) -> u64 {
        let (buf, size) = unsafe { bm64(header) };
        let (start, len) = ops64::find_next_forward_run_set(buf, size, from);
        unsafe { *starting_index = start };
        len
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindFirstRunClear64(
        header: *const RtlBitmap64,
        starting_index: *mut u64,
    ) -> u64 {
        let (buf, size) = unsafe { bm64(header) };
        let (start, len) = ops64::find_first_run_clear(buf, size);
        unsafe { *starting_index = start };
        len
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindLastBackwardRunClear64(
        header: *const RtlBitmap64,
        from: u64,
        starting_index: *mut u64,
    ) -> u64 {
        let (buf, size) = unsafe { bm64(header) };
        let (start, len) = ops64::find_last_backward_run_clear(buf, size, from);
        unsafe { *starting_index = start };
        len
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindClearRuns64(
        header: *const RtlBitmap64,
        run_array: *mut RtlBitmapRun64,
        array_size: u32,
        locate_longest: u8,
    ) -> u32 {
        let (buf, size) = unsafe { bm64(header) };
        let use_size = (array_size as usize).min(64);
        let mut runs_buf: [(u64, u64); 64] = [(0, 0); 64];
        let count =
            ops64::find_clear_runs(buf, size, &mut runs_buf[..use_size], locate_longest != 0);
        for i in 0..count as usize {
            let entry = unsafe { &mut *run_array.add(i) };
            entry.starting_index = runs_buf[i].0;
            entry.number_of_bits = runs_buf[i].1;
        }
        count as u32
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindLongestRunClear64(
        header: *const RtlBitmap64,
        starting_index: *mut u64,
    ) -> u64 {
        let (buf, size) = unsafe { bm64(header) };
        let (start, len) = ops64::find_longest_run_clear(buf, size);
        unsafe { *starting_index = start };
        len
    }

    #[no_mangle]
    pub unsafe extern "system" fn RtlFindLongestRunSet64(
        header: *const RtlBitmap64,
        starting_index: *mut u64,
    ) -> u64 {
        let (buf, size) = unsafe { bm64(header) };
        let (start, len) = ops64::find_longest_run_set(buf, size);
        unsafe { *starting_index = start };
        len
    }
}
