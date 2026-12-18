// Compile the shipping arithmetic at both guest widths on the host.
macro_rules! guest {
    ($name:ident, $word:ty, $wide:ty, $proof:ident) => {
        pub(crate) mod $name {
            type VadWord = $word;
            const PAGE_SHIFT: u32 = 12;
            const PAGE_SIZE: usize = 1 << PAGE_SHIFT;

            pub(crate) mod range {
                include!("../../../ntoskrnl-rust/src/ARM3/vad_range.rs");
            }

            #[cfg(kani)]
            #[kani::proof]
            fn $proof() {
                let size: VadWord = kani::any();
                let align: VadWord = kani::any();
                let base: VadWord = kani::any();
                let limit: VadWord = kani::any();
                let fixed: bool = kani::any();
                // Independent oracle: round in a wider word so overflow
                // is representable even at the last byte of the address space.
                let page = PAGE_SIZE as $wide;
                let bytes = (size as $wide).div_ceil(page) * page;
                let valid = size != 0
                    && bytes <= VadWord::MAX as $wide
                    && align >= PAGE_SIZE as VadWord
                    && align & (align - 1) == 0;
                let layout = range::Layout::new(size, align);
                assert_eq!(layout.is_some(), valid);
                if let Some(layout) = layout {
                    assert_eq!(layout.bytes() as $wide, bytes);
                    assert_eq!(layout.fits(limit), bytes <= limit as $wide + 1);
                    let offset = base & (align - 1);
                    let start = if fixed { base - offset } else { base };
                    let end = start as $wide + bytes - 1;
                    let result = if fixed {
                        layout.fixed(base, limit)
                    } else {
                        layout.selected(base, limit)
                    };
                    assert_eq!(
                        result.is_some(),
                        (fixed || offset == 0) && end <= limit as $wide
                    );
                    if let Some(range) = result {
                        assert_eq!(range.first(), start);
                        assert_eq!(range.last() as $wide, end);
                        let (lo, hi) = range.vpns();
                        assert_eq!(lo as $wide * page, start as $wide);
                        assert_eq!((hi as $wide + 1) * page, end + 1);
                        assert!(lo <= hi);
                    }
                }
            }

            #[test]
            fn size_alignment_and_inclusive_ceiling() {
                use range::Layout;
                let page = PAGE_SIZE as VadWord;
                assert!(Layout::new(0, page).is_none());
                assert!(Layout::new(VadWord::MAX, page).is_none());
                for invalid in [0, 1, page / 2, page * 3] {
                    assert!(Layout::new(page, invalid).is_none());
                }
                let Some(layout) = Layout::new(page + 1, page * 16) else {
                    panic!()
                };
                assert_eq!(layout.bytes(), 2 * page);
                assert!(!layout.fits(2 * page - 2));
                assert!(layout.selected(page, VadWord::MAX).is_none());
                let Some(fixed) = layout.fixed(17 * page, 18 * page - 1) else {
                    panic!()
                };
                assert_eq!(fixed.first(), 16 * page);
                assert_eq!(fixed.last(), 18 * page - 1);
                assert_eq!(fixed.vpns(), (16, 17));
                assert!(layout.fixed(17 * page, 18 * page - 2).is_none());
                let Some(two) = Layout::new(page + 1, page) else {
                    panic!()
                };
                assert!(two
                    .selected(VadWord::MAX - page + 1, VadWord::MAX)
                    .is_none());
                assert!(two
                    .selected(VadWord::MAX - 2 * page + 1, VadWord::MAX)
                    .is_some());
            }
        }
    };
}

guest!(x86, u32, u64, vad_arithmetic_32);
guest!(wide, u64, u128, vad_arithmetic_64);

#[test]
fn shared_data_is_a_fixed_mapping_above_the_i386_search_limit() {
    let Some(page) = x86::range::Layout::new(4096, 4096) else {
        panic!()
    };
    assert!(page.selected(0x7ffe0000, 0x7ffdffff).is_none());
    assert!(page.fixed(0x7ffe0000, 0x7ffeffff).is_some());
}

#[cfg(any(test, kani))]
mod ownership {
    use super::super::vad_access::{with_live, Backend};
    use core::cell::Cell;
    struct Model<'a> {
        stage: &'a Cell<u8>,
        live: bool,
        found: bool,
    }

    // SAFETY: a synchronous single-thread model, with no native storage.
    unsafe impl Backend for Model<'_> {
        type Cursor = u8;
        type Error = ();
        type Output = u8;
        unsafe fn enter_and_check(&self) -> bool {
            assert_eq!(self.stage.replace(1), 0);
            self.live
        }
        unsafe fn leave(&self) {
            let before = self.stage.get();
            assert!(before == 1 || before == 2);
            self.stage.set(before + 2);
        }
        unsafe fn search(&self) -> Result<u8, ()> {
            assert_eq!(self.stage.get(), 1);
            assert!(self.live);
            self.found.then_some(42).ok_or(())
        }
        unsafe fn publish(&self, cursor: u8) -> u8 {
            assert_eq!(cursor, 42);
            assert_eq!(self.stage.replace(2), 1);
            7
        }
    }

    fn run(live: bool, found: bool, insert: bool) {
        let stage = Cell::new(0);
        let model = Model {
            stage: &stage,
            live,
            found,
        };
        // SAFETY: the local model is never touched outside this scope.
        let result = unsafe {
            with_live(model, |address| {
                let cursor = address.search()?;
                if insert {
                    Ok(address.insert(cursor))
                } else {
                    Err(())
                }
            })
        };
        assert_eq!(stage.get(), if live && found && insert { 4 } else { 3 });
        assert_eq!(
            result,
            live.then_some(if found && insert { Ok(7) } else { Err(()) })
        );
    }

    #[test]
    fn delete_miss_abandon_insert() {
        run(false, true, true);
        run(true, false, true);
        run(true, true, false);
        run(true, true, true);
    }

    #[cfg(kani)]
    #[kani::proof]
    fn vad_lifetime_balance() {
        run(kani::any(), kani::any(), kani::any());
    }
}
