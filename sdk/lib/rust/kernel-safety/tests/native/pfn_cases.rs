use super::pfn_view::{with_pages, Locked};
use core::{cell::Cell, ptr::NonNull};

#[derive(Default)]
struct Entry {
    count: Cell<u16>,
    swap: usize,
    next: *mut Entry,
}

struct Table<'a> {
    entries: *mut Entry,
    bits: Option<u32>,
    level: &'a Cell<u8>,
    saved: u8,
    probes: &'a Cell<u32>,
}

impl Drop for Table<'_> {
    fn drop(&mut self) {
        assert_eq!(self.level.replace(self.saved), 2);
    }
}

// SAFETY: there are four stable entries. No other code uses the entries
// in this scope. Page 2 models a physical hole in the database.
unsafe impl Locked for Table<'_> {
    type Entry = Entry;
    fn base(&self) -> *mut Entry {
        self.entries
    }
    fn highest(&self) -> usize {
        3
    }
    fn bitmap_bits(&self) -> Option<u32> {
        self.bits
    }
    fn present(&self, bit: u32) -> bool {
        assert_eq!(self.level.get(), 2);
        assert!(Some(bit) < self.bits);
        self.probes.set(self.probes.get() + 1);
        bit != 2
    }
    unsafe fn swap(&self, entry: NonNull<Entry>) -> usize {
        unsafe { entry.as_ref().swap }
    }
    unsafe fn references(&self, entry: NonNull<Entry>) -> u16 {
        unsafe { entry.as_ref().count.get() }
    }
    unsafe fn next(&self, entry: NonNull<Entry>) -> *mut Entry {
        unsafe { entry.as_ref().next }
    }
    unsafe fn reference(&self, n: usize) {
        assert_eq!(self.level.get(), 2);
        let count = unsafe { &(*self.entries.add(n)).count };
        count.set(count.get() + 1);
    }
}

#[test]
fn sparse_database_and_lru_handoff() {
    let mut data: [Entry; 4] = Default::default();
    data[1].swap = 0x1234;
    data[1].count.set(1);
    data[3].count.set(2);
    let base = data.as_mut_ptr();
    let last = base.wrapping_add(3);
    // SAFETY: use the original array pointer for setup and later reads.
    unsafe { (*base.add(1)).next = last };
    let level = Cell::new(1);
    let probes = Cell::new(0);
    let acquire = |bits| Table {
        entries: base,
        bits,
        saved: level.replace(2),
        level: &level,
        probes: &probes,
    };
    for bits in [None, Some(0), Some(1)] {
        with_pages(acquire(bits), |pages| assert!(pages.frame(1).is_none()));
        assert_eq!(level.get(), 1);
    }
    assert_eq!(probes.get(), 0);
    let selected = with_pages(acquire(Some(4)), |pages| {
        assert!(pages.frame(4).is_none());
        assert!(pages.frame(usize::MAX).is_none());
        assert_eq!(probes.get(), 0);
        assert!(pages.frame(2).is_none());
        assert!(pages.link(base.wrapping_add(2)).is_err());
        assert!(pages.link(base.wrapping_add(4)).is_err());
        assert!(pages.link(base.wrapping_byte_add(1)).is_err());
        assert!(pages.link(base.wrapping_sub(1)).is_err());
        assert!(matches!(pages.link(core::ptr::null_mut()), Ok(None)));
        let Some(page) = pages.frame(1) else { panic!() };
        // SAFETY: the modeled swap field and LRU link are initialized.
        unsafe {
            assert_eq!(page.swap_entry(), 0x1234);
            assert_eq!(page.references(), 1);
            let Ok(Some(next)) = page.next_user() else {
                panic!()
            };
            assert!(matches!(next.next_user(), Ok(None)));
            next.reference_for_return()
        }
    });
    assert_eq!(selected, Some(3));
    assert_eq!(level.get(), 1);
    assert_eq!(unsafe { (*last).count.get() }, 3);
    for count in [0, u16::MAX] {
        unsafe { (*last).count.set(count) };
        with_pages(acquire(Some(4)), |pages| {
            let Ok(Some(end)) = pages.link(last) else {
                panic!()
            };
            assert!(unsafe { end.reference_for_return() }.is_none());
        });
        assert_eq!(unsafe { (*last).count.get() }, count);
        assert_eq!(level.get(), 1);
    }
}

#[cfg(kani)]
#[kani::proof]
fn pfn_reference_before_unlock() {
    let old: u16 = kani::any();
    let mut data = [
        Entry::default(),
        Entry::default(),
        Entry::default(),
        Entry::default(),
    ];
    data[1].count.set(old);
    let entries = data.as_mut_ptr();
    let level = Cell::new(2);
    let probes = Cell::new(0);
    let table = Table {
        entries,
        bits: Some(4),
        saved: 1,
        level: &level,
        probes: &probes,
    };
    let returned = with_pages(table, |pages| {
        let Some(frame) = pages.frame(1) else {
            panic!()
        };
        // SAFETY: the model owns the page and the initialized count.
        unsafe { frame.reference_for_return() }
    });
    assert_eq!(level.get(), 1);
    assert_eq!(probes.get(), 1);
    let valid = old > 0 && old != u16::MAX;
    assert_eq!(returned, valid.then_some(1));
    assert_eq!(data[1].count.get(), if valid { old + 1 } else { old });
}
