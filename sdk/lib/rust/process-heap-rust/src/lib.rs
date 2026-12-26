//! `GlobalAlloc` over the process heap, as HeapAlloc(GetProcessHeap()) does it.
//!
//! No memory is a null pointer, never a crash here: `try_reserve` and code that calls
//! `alloc::alloc::alloc` itself (zlib-rs) see it and can report it. `Vec::push` and the like
//! panic through `handle_alloc_error`, so code that reads sizes from files uses `try_reserve`.
#![cfg_attr(not(test), no_std)]

#[cfg(windows)]
use core::alloc::GlobalAlloc;
use core::alloc::Layout;

/// What the allocator needs of a heap; blocks start on a multiple of `ALIGN`.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
trait Heap {
    /// MEMORY_ALLOCATION_ALIGNMENT: 16 on 64-bit, 8 on 32-bit.
    const ALIGN: usize = 2 * size_of::<usize>();
    unsafe fn alloc(&self, size: usize, zero: bool) -> *mut u8;
    unsafe fn realloc(&self, block: *mut u8, size: usize) -> *mut u8;
    unsafe fn free(&self, block: *mut u8);
}

/// A larger alignment than the heap's: a longer block, with its real start kept in the word
/// below the address handed out.
unsafe fn alloc_in<H: Heap>(heap: &H, layout: Layout, zero: bool) -> *mut u8 {
    let (size, align) = (layout.size(), layout.align());
    if align <= H::ALIGN {
        return heap.alloc(size, zero);
    }
    let Some(whole) = size.checked_add(align) else {
        return core::ptr::null_mut();
    };
    let block = heap.alloc(whole, zero);
    if block.is_null() {
        return block;
    }
    // The heap's alignment is at least a word's, so 1 to `align` bytes further leaves room for one.
    let user = block.add(align - (block as usize & (align - 1)));
    (user as *mut *mut u8).sub(1).write(block);
    user
}

unsafe fn free_in<H: Heap>(heap: &H, user: *mut u8, layout: Layout) {
    let block = if layout.align() <= H::ALIGN { user } else { (user as *mut *mut u8).sub(1).read() };
    heap.free(block)
}

/// The old block stays as it was when there is no memory for the new one.
unsafe fn realloc_in<H: Heap>(heap: &H, user: *mut u8, layout: Layout, size: usize) -> *mut u8 {
    if layout.align() <= H::ALIGN {
        return heap.realloc(user, size);
    }
    let new = alloc_in(heap, Layout::from_size_align_unchecked(size, layout.align()), false);
    if !new.is_null() {
        core::ptr::copy_nonoverlapping(user, new, layout.size().min(size));
        free_in(heap, user, layout);
    }
    new
}

#[cfg(windows)]
pub struct ProcessHeap;

#[cfg(windows)]
const HEAP_ZERO_MEMORY: u32 = 8;

#[cfg(windows)]
mod process {
    use super::*;
    use ntdll_sys::nt::{NtCurrentPeb, RtlAllocateHeap, RtlFreeHeap, RtlReAllocateHeap};

    impl Heap for ProcessHeap {
        unsafe fn alloc(&self, size: usize, zero: bool) -> *mut u8 {
            RtlAllocateHeap((*NtCurrentPeb()).ProcessHeap, if zero { HEAP_ZERO_MEMORY } else { 0 }, size as _).cast()
        }
        unsafe fn realloc(&self, block: *mut u8, size: usize) -> *mut u8 {
            RtlReAllocateHeap((*NtCurrentPeb()).ProcessHeap, 0, block.cast(), size as _).cast()
        }
        unsafe fn free(&self, block: *mut u8) {
            RtlFreeHeap((*NtCurrentPeb()).ProcessHeap, 0, block.cast());
        }
    }

    unsafe impl GlobalAlloc for ProcessHeap {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            alloc_in(self, layout, false)
        }
        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            alloc_in(self, layout, true)
        }
        unsafe fn dealloc(&self, user: *mut u8, layout: Layout) {
            free_in(self, user, layout)
        }
        unsafe fn realloc(&self, user: *mut u8, layout: Layout, size: usize) -> *mut u8 {
            realloc_in(self, user, layout, size)
        }
    }

    #[global_allocator]
    static HEAP: ProcessHeap = ProcessHeap;
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::{Cell, RefCell};
    use std::collections::BTreeMap;

    /// A heap that hands out the least alignment it promises, knows its blocks, and runs dry.
    #[derive(Default)]
    struct Fake {
        blocks: RefCell<BTreeMap<usize, (usize, Layout, usize)>>,
        left: Cell<Option<usize>>,
    }

    impl Heap for Fake {
        unsafe fn alloc(&self, size: usize, zero: bool) -> *mut u8 {
            if self.left.get() == Some(0) || size > 1 << 30 {
                return core::ptr::null_mut();
            }
            self.left.set(self.left.get().map(|n| n - 1));
            let real = Layout::from_size_align(size + Self::ALIGN + 64, 256).unwrap();
            let base = std::alloc::alloc(real);
            base.write_bytes(0xA5, real.size());
            // ALIGN past a multiple of 256: aligned to ALIGN and to nothing larger.
            let block = base.add(Self::ALIGN);
            if zero {
                block.write_bytes(0, size);
            }
            self.blocks.borrow_mut().insert(block as usize, (base as usize, real, size));
            block
        }
        unsafe fn realloc(&self, block: *mut u8, size: usize) -> *mut u8 {
            let old = self.blocks.borrow()[&(block as usize)].2;
            let new = self.alloc(size, false);
            if !new.is_null() {
                core::ptr::copy_nonoverlapping(block, new, old.min(size));
                self.free(block);
            }
            new
        }
        unsafe fn free(&self, block: *mut u8) {
            let (base, real, size) = self.blocks.borrow_mut().remove(&(block as usize)).expect("not a block of this heap");
            assert!((size..real.size() - Self::ALIGN).all(|i| *block.add(i) == 0xA5), "written past the end");
            std::alloc::dealloc(base as *mut u8, real);
        }
    }

    const SIZES: [usize; 9] = [1, 7, 8, 16, 63, 64, 65, 4096, 100_000];

    fn layouts() -> impl Iterator<Item = Layout> {
        (0..13).flat_map(|a| SIZES.map(|s| Layout::from_size_align(s, 1 << a).unwrap()))
    }

    #[test]
    fn blocks_are_aligned_and_whole() {
        let heap = Fake::default();
        for layout in layouts() {
            unsafe {
                let zeroed = alloc_in(&heap, layout, true);
                assert_eq!(zeroed as usize % layout.align(), 0, "{layout:?}");
                assert!((0..layout.size()).all(|i| *zeroed.add(i) == 0), "{layout:?}");
                zeroed.write_bytes(0x11, layout.size());
                free_in(&heap, zeroed, layout);
            }
        }
        assert!(heap.blocks.borrow().is_empty());
    }

    #[test]
    fn resizing_keeps_the_bytes() {
        let heap = Fake::default();
        for layout in layouts() {
            for size in SIZES {
                unsafe {
                    let p = alloc_in(&heap, layout, false);
                    (0..layout.size()).for_each(|i| *p.add(i) = i as u8);
                    let q = realloc_in(&heap, p, layout, size);
                    assert_eq!(q as usize % layout.align(), 0);
                    assert!((0..layout.size().min(size)).all(|i| *q.add(i) == i as u8), "{layout:?} to {size}");
                    free_in(&heap, q, Layout::from_size_align(size, layout.align()).unwrap());
                }
            }
        }
        assert!(heap.blocks.borrow().is_empty());
    }

    #[test]
    fn no_memory_is_null_and_loses_nothing() {
        let heap = Fake::default();
        for layout in layouts() {
            unsafe {
                heap.left.set(Some(0));
                assert!(alloc_in(&heap, layout, false).is_null() && alloc_in(&heap, layout, true).is_null());
                heap.left.set(Some(1));
                let p = alloc_in(&heap, layout, false);
                (0..layout.size()).for_each(|i| *p.add(i) = i as u8);
                assert!(realloc_in(&heap, p, layout, layout.size() * 2).is_null(), "{layout:?}");
                assert!((0..layout.size()).all(|i| *p.add(i) == i as u8), "{layout:?}: the old block changed");
                free_in(&heap, p, layout);
            }
        }
        heap.left.set(None);
        // The size with the room for the alignment does not fit a usize.
        let huge = Layout::from_size_align(isize::MAX as usize - 4095, 4096).unwrap();
        assert!(unsafe { alloc_in(&heap, huge, false) }.is_null());
        assert!(heap.blocks.borrow().is_empty());
    }
}
