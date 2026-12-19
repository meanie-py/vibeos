// An inclusive VAD extent, in the address width of the target. Layout is
// validated before either range finder can round or shift its arguments.
use super::{VadWord as Word, PAGE_SHIFT, PAGE_SIZE};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Layout {
    bytes: Word,
    align: Word,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct VadRange {
    first: Word,
    last: Word,
}

impl Layout {
    pub(crate) fn new(length: Word, align: Word) -> Option<Self> {
        let page = PAGE_SIZE as Word;
        if length == 0 || align < page || !align.is_power_of_two() {
            return None;
        }
        let mask = page - 1;
        Some(Self {
            bytes: length.checked_add(mask)? & !mask,
            align,
        })
    }

    pub(crate) fn alignment(self) -> Word {
        self.align
    }

    pub(crate) fn bytes(self) -> Word {
        self.bytes
    }

    /// Reject impossible requests before the native top-down search adds
    /// its aligned lower bound to the requested length.
    pub(crate) fn fits(self, ceiling: Word) -> bool {
        self.bytes - 1 <= ceiling
    }

    /// A search has already selected a gap. Rounding its base could move
    /// the mapping out of that gap and invalidate its insertion parent.
    pub(crate) fn selected(self, first: Word, ceiling: Word) -> Option<VadRange> {
        if first & (self.align - 1) != 0 {
            return None;
        }
        let last = first.checked_add(self.bytes - 1)?;
        (last <= ceiling).then_some(VadRange { first, last })
    }

    /// The fixed-address caller supplies the size from the aligned base.
    /// Reserved mappings (notably i386 shared user data) may sit above
    /// the automatic placement limit but must still fit in user space.
    pub(crate) fn fixed(self, requested: Word, user_limit: Word) -> Option<VadRange> {
        self.selected(requested & !(self.align - 1), user_limit)
    }
}

impl VadRange {
    pub(crate) fn first(self) -> Word {
        self.first
    }

    pub(crate) fn last(self) -> Word {
        self.last
    }

    pub(crate) fn vpns(self) -> (Word, Word) {
        (self.first >> PAGE_SHIFT, self.last >> PAGE_SHIFT)
    }
}
