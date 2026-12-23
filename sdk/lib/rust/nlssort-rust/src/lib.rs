//! Windows-10 sort keys (LCMapString LCMAP_SORTKEY) and string comparison (CompareString)
//! over `media/nls/sortdefault.nls`, the file `tools/codegen sortdefault` builds from
//! Microsoft's published sorting-weight table. The layout is documented in
//! `tools/vibeos-codegen/src/sortdefault.rs`.
//!
//! This is a port of Wine's kernelbase `get_sortkey` / `compare_string`
//! (dll/win32/kernelbase/wine/locale.c), which implements the Windows-10 algorithm and passes
//! Wine's own test_unicode_sorting. kernel32's first Win10 path (string/ntsort.rs) was a
//! re-derivation from the XP layout: plain (SM, AW) primaries for everything, so ideographs
//! (script 5, "Extension A": primary FD FF AW DW), kana (script 3: the four extra-weight
//! levels), Jamo (script 4: composed through the JAMOSORT table) and SORT_DIGITSASNUMBERS
//! were all wrong. Following Wine's structure step for step is what makes those match.
//!
//! Differences from Wine, all in representation, not behaviour:
//! * Wine expands each locale's exceptions into whole 256-entry key pages; here an
//!   exception list is binary-searched, then the default key is used.
//! * Wine looks a compression up only when the key's case byte carries a CASE_COMPR_* hint,
//!   which its table compiler adds; ours has no hints, so every unit is looked up in the
//!   locale's compression tables. A unit that starts no compression finds nothing, so the
//!   result is the same.
//! * Scratch memory past the inline buffers comes from the caller's [`Heap`]; when it fails
//!   the call reports [`Error::NoMemory`] instead of Wine's silently shortened key.
#![no_std]

/// Where key buffers grow when a string outruns the inline space.
pub trait Heap {
    /// `n` bytes, or null.
    ///
    /// # Safety
    /// The implementation must return memory valid for `n` bytes, or null.
    unsafe fn alloc(&self, n: usize) -> *mut u8;
    /// # Safety
    /// `p` came from `alloc` on this heap.
    unsafe fn free(&self, p: *mut u8);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    /// The key did not fit; the sections that fit were written. ERROR_INSUFFICIENT_BUFFER.
    InsufficientBuffer,
    /// A scratch buffer could not be grown. ERROR_NOT_ENOUGH_MEMORY.
    NoMemory,
}

// CompareString / LCMapString flags (winnls.h).
pub const NORM_IGNORECASE: u32 = 0x0000_0001;
pub const NORM_IGNORENONSPACE: u32 = 0x0000_0002;
pub const NORM_IGNORESYMBOLS: u32 = 0x0000_0004;
pub const SORT_DIGITSASNUMBERS: u32 = 0x0000_0008;
pub const LINGUISTIC_IGNORECASE: u32 = 0x0000_0010;
pub const LINGUISTIC_IGNOREDIACRITIC: u32 = 0x0000_0020;
pub const SORT_STRINGSORT: u32 = 0x0000_1000;
pub const NORM_IGNOREKANATYPE: u32 = 0x0001_0000;
pub const NORM_IGNOREWIDTH: u32 = 0x0002_0000;
pub const NORM_LINGUISTIC_CASING: u32 = 0x0800_0000;

pub const FIND_STARTSWITH: u32 = 0x0010_0000;
pub const FIND_ENDSWITH: u32 = 0x0020_0000;
pub const FIND_FROMSTART: u32 = 0x0040_0000;

pub const MAGIC: u32 = u32::from_le_bytes(*b"SORT");
pub const LAYOUT_VERSION: u32 = 1;
const HEADER_FIELDS: usize = 17;
const GUID_RECORD: usize = 16 + 4 * 5 + 8 * 7;
const NAME_RECORD: usize = 24;
// GUID record flags (tools/vibeos-codegen/src/sortdefault.rs FLAG_*).
const FLAG_REVERSE_DIACRITICS: u32 = 0x1;
const FLAG_THREE_BYTE_WEIGHTS: u32 = 0x8;

// Script members (Wine's enum sortkey_script).
const SCRIPT_UNSORTABLE: u8 = 0;
const SCRIPT_NONSPACE_MARK: u8 = 1;
const SCRIPT_EXPANSION: u8 = 2;
const SCRIPT_EASTASIA_SPECIAL: u8 = 3;
const SCRIPT_JAMO_SPECIAL: u8 = 4;
const SCRIPT_EXTENSION_A: u8 = 5;
const SCRIPT_PUNCTUATION: u8 = 6;
const SCRIPT_SYMBOL_1: u8 = 7;
const SCRIPT_SYMBOL_6: u8 = 12;
const SCRIPT_DIGIT: u8 = 13;
const SCRIPT_HEBREW: u8 = 40;
const SCRIPT_ARABIC: u8 = 41;
const SCRIPT_KANA: u8 = 34;
const SCRIPT_PUA_FIRST: u8 = 169;
const SCRIPT_PUA_LAST: u8 = 175;
const SCRIPT_CJK_FIRST: u8 = 192;
const SCRIPT_CJK_LAST: u8 = 239;

// Case-weight bits.
const CASE_FULLWIDTH: u8 = 0x01;
const CASE_FULLSIZE: u8 = 0x02;
const CASE_SUBSCRIPT: u8 = 0x08;
const CASE_UPPER: u8 = 0x10;
const CASE_KATAKANA: u8 = 0x20;

/// Bounds the expansion chain on a malformed table (the real one nests at most twice).
const MAX_EXPANSION_DEPTH: usize = 16;

#[inline]
fn r16(b: &[u8], o: usize) -> u16 {
    match b.get(o..o + 2) {
        Some(s) => u16::from_le_bytes([s[0], s[1]]),
        None => 0,
    }
}
#[inline]
fn r32(b: &[u8], o: usize) -> u32 {
    match b.get(o..o + 4) {
        Some(s) => u32::from_le_bytes([s[0], s[1], s[2], s[3]]),
        None => 0,
    }
}

/// A validated sortdefault.nls.
#[derive(Clone, Copy)]
pub struct Nls<'a> {
    b: &'a [u8],
    n_guids: usize,
    guids: usize,
    n_names: usize,
    names: usize,
    n_exp: usize,
    exp: usize,
    n_jamo: usize,
    jamo: usize,
    keys: usize,
}

impl<'a> Nls<'a> {
    /// None unless every section the header declares lies inside `b`.
    pub fn parse(b: &'a [u8]) -> Option<Nls<'a>> {
        if b.len() < HEADER_FIELDS * 4 || r32(b, 0) != MAGIC || r32(b, 4) != LAYOUT_VERSION || r32(b, 64) as usize != b.len() {
            return None;
        }
        let f = |i: usize| r32(b, i * 4) as usize;
        let fits = |off: usize, n: usize, size: usize| n.checked_mul(size).and_then(|x| off.checked_add(x)).is_some_and(|e| e <= b.len());
        let nls = Nls {
            b,
            n_guids: f(3),
            guids: f(4),
            n_names: f(5),
            names: f(6),
            n_exp: f(7),
            exp: f(8),
            n_jamo: f(13),
            jamo: f(14),
            keys: f(15),
        };
        if !fits(nls.keys, 0x10000, 4)
            || !fits(nls.guids, nls.n_guids, GUID_RECORD)
            || !fits(nls.names, nls.n_names, NAME_RECORD)
            || !fits(nls.exp, nls.n_exp, 8)
            || !fits(nls.jamo, nls.n_jamo, 8)
        {
            return None;
        }
        for g in 0..nls.n_guids {
            let r = nls.guids + g * GUID_RECORD;
            if !fits(r32(b, r + 20) as usize, r32(b, r + 24) as usize, 8) || !fits(r32(b, r + 28) as usize, r32(b, r + 32) as usize, 8) {
                return None;
            }
            for k in 2..=8usize {
                let c = r + 36 + (k - 2) * 8;
                if !fits(r32(b, c) as usize, r32(b, c + 4) as usize, compression_size(k)) {
                    return None;
                }
            }
        }
        Some(nls)
    }

    /// The sort for a locale name: its own GUID, else its parent's ("fr-CA" -> "fr"),
    /// matched ASCII-case-insensitively; the default table when neither is listed.
    pub fn sort_for_name(&self, name: &[u16]) -> Sort<'a> {
        let mut len = name.iter().position(|&c| c == 0).unwrap_or(name.len());
        loop {
            if let Some(g) = self.find_name(&name[..len]) {
                return self.sort_for_guid(g);
            }
            match name[..len].iter().rposition(|&c| c == b'-' as u16 || c == b'_' as u16) {
                Some(cut) if cut > 0 => len = cut,
                _ => return Sort { nls: *self, guid: None, flags: 0 },
            }
        }
    }

    fn find_name(&self, name: &[u16]) -> Option<usize> {
        if name.is_empty() || name.len() > NAME_RECORD - 2 {
            return None;
        }
        (0..self.n_names).find_map(|i| {
            let rec = self.names + i * NAME_RECORD;
            let stored = &self.b[rec..rec + NAME_RECORD - 2];
            let n = stored.iter().position(|&c| c == 0).unwrap_or(stored.len());
            let same = n == name.len() && stored[..n].iter().zip(name).all(|(&a, &w)| (a as u16 | 0x20) == (w | 0x20));
            let g = r16(self.b, rec + NAME_RECORD - 2) as usize;
            (same && g < self.n_guids).then_some(g)
        })
    }

    fn sort_for_guid(&self, g: usize) -> Sort<'a> {
        let rec = self.guids + g * GUID_RECORD;
        Sort { nls: *self, guid: Some(rec), flags: r32(self.b, rec + 16) }
    }

    /// Whether `guid` (GUID-struct bytes) names a sort in this table (Wine's find_sortguid).
    pub fn has_guid(&self, guid: &[u8; 16]) -> bool {
        *guid == DEFAULT_SORT_GUID || (0..self.n_guids).any(|g| self.b[self.guids + g * GUID_RECORD..][..16] == guid[..])
    }

    /// The table's NLSVERSION (GetNLSVersionEx's dwNLSVersion and dwDefinedVersion).
    pub fn version(&self) -> u32 {
        r32(self.b, 8)
    }

    #[inline]
    fn default_key(&self, c: u16) -> u32 {
        r32(self.b, self.keys + c as usize * 4)
    }

    /// JAMOSORT row `idx` (Wine's jamo index): is_old, leading, vowel, trailing, weight.
    fn jamo(&self, idx: usize) -> [u8; 5] {
        if idx >= self.n_jamo {
            return [0; 5];
        }
        let o = self.jamo + idx * 8 + 2;
        [self.b[o], self.b[o + 1], self.b[o + 2], self.b[o + 3], self.b[o + 4]]
    }

    fn expansion(&self, idx: usize) -> Option<(u16, u16)> {
        (idx < self.n_exp).then(|| (r16(self.b, self.exp + idx * 8 + 2), r16(self.b, self.exp + idx * 8 + 4)))
    }
}

/// Bytes per compression entry of `k` code points: k WORDs padded to a DWORD, then a key.
fn compression_size(k: usize) -> usize {
    (2 * k + 3) / 4 * 4 + 4
}

/// One locale's sort.
#[derive(Clone, Copy)]
pub struct Sort<'a> {
    nls: Nls<'a>,
    /// Byte offset of the GUID record; None is the default table with no tailoring.
    guid: Option<usize>,
    flags: u32,
}

/// An exception list (offset, count) or none.
#[derive(Clone, Copy)]
struct Except(usize, usize);

#[derive(Clone, Copy, Default)]
struct W {
    primary: u8,
    script: u8,
    diacritic: u8,
    case: u8,
}

impl W {
    fn from(v: u32) -> W {
        W { primary: v as u8, script: (v >> 8) as u8, diacritic: (v >> 16) as u8, case: (v >> 24) as u8 }
    }
    /// The expansion index a SCRIPT_EXPANSION key carries in its high 16 bits.
    fn expansion_index(self) -> usize {
        (self.diacritic as usize | (self.case as usize) << 8) & 0x3fff
    }
}

/// The sort GUID of the default table, which the source lists no GUID record for (Wine's
/// test_GetNLSVersion guid_def: en-US, the invariant locale, any unlisted name).
pub const DEFAULT_SORT_GUID: [u8; 16] = [0x01, 0, 0, 0, 0xee, 0x57, 0x5c, 0x1e, 0x00, 0xb4, 0xd0, 0x00, 0x0b, 0xb1, 0xe1, 0x1e];

impl<'a> Sort<'a> {
    /// This sort's GUID as GUID-struct bytes (GetNLSVersionEx's guidCustomVersion).
    pub fn guid(&self) -> [u8; 16] {
        let Some(rec) = self.guid else { return DEFAULT_SORT_GUID };
        let mut g = [0u8; 16];
        g.copy_from_slice(&self.nls.b[rec..rec + 16]);
        g
    }

    fn except(&self, flags: u32) -> Except {
        let Some(rec) = self.guid else { return Except(0, 0) };
        let b = self.nls.b;
        let (eo, en) = (r32(b, rec + 20) as usize, r32(b, rec + 24) as usize);
        let (lo, ln) = (r32(b, rec + 28) as usize, r32(b, rec + 32) as usize);
        // The linguistic-casing table replaces the plain one, as Wine's ling_except.
        if flags & NORM_LINGUISTIC_CASING != 0 && en != 0 && ln != 0 {
            Except(lo, ln)
        } else {
            Except(eo, en)
        }
    }

    fn weights(&self, c: u16, e: Except) -> W {
        let b = self.nls.b;
        let (mut lo, mut hi) = (0usize, e.1);
        while lo < hi {
            let mid = (lo + hi) / 2;
            let cp = r32(b, e.0 + mid * 8);
            if cp == c as u32 {
                return W::from(r32(b, e.0 + mid * 8 + 4));
            }
            if cp < c as u32 {
                lo = mid + 1
            } else {
                hi = mid
            }
        }
        W::from(self.nls.default_key(c))
    }

    /// The longest compression starting at `s[0]` (8 units down to 2): (key, extra units).
    fn compression(&self, s: &[u16]) -> Option<(u32, usize)> {
        let rec = self.guid?;
        let b = self.nls.b;
        for k in (2..=s.len().min(8)).rev() {
            let c = rec + 36 + (k - 2) * 8;
            let (off, n) = (r32(b, c) as usize, r32(b, c + 4) as usize);
            let size = compression_size(k);
            let (mut lo, mut hi) = (0usize, n);
            while lo < hi {
                let mid = (lo + hi) / 2;
                let e = off + mid * size;
                let ord = (0..k).map(|i| r16(b, e + i * 2).cmp(&s[i])).find(|o| o.is_ne()).unwrap_or(core::cmp::Ordering::Equal);
                match ord {
                    core::cmp::Ordering::Equal => return Some((r32(b, e + size - 4), k - 1)),
                    core::cmp::Ordering::Less => lo = mid + 1,
                    core::cmp::Ordering::Greater => hi = mid,
                }
            }
        }
        None
    }

    fn three_byte(&self) -> bool {
        self.flags & FLAG_THREE_BYTE_WEIGHTS != 0
    }
}

const INLINE: usize = 128;

/// One section of a key under construction (Wine's struct sortkey): bytes past `max` are
/// dropped, as there; `max` 0 disables the section.
struct Key<'h> {
    inline: [u8; INLINE],
    heap_buf: *mut u8,
    len: usize,
    max: usize,
    heap: &'h dyn Heap,
    failed: bool,
}

impl<'h> Key<'h> {
    fn new(heap: &'h dyn Heap, max: usize) -> Self {
        Key { inline: [0; INLINE], heap_buf: core::ptr::null_mut(), len: 0, max, heap, failed: false }
    }

    fn push(&mut self, v: u8) {
        if self.len >= self.max {
            return;
        }
        if self.heap_buf.is_null() {
            if self.len < INLINE {
                self.inline[self.len] = v;
                self.len += 1;
                return;
            }
            // SAFETY: Heap::alloc returns `max` writable bytes or null.
            let p = unsafe { self.heap.alloc(self.max) };
            if p.is_null() {
                self.failed = true;
                self.max = 0;
                return;
            }
            unsafe { core::ptr::copy_nonoverlapping(self.inline.as_ptr(), p, self.len) };
            self.heap_buf = p;
        }
        unsafe { *self.heap_buf.add(self.len) = v };
        self.len += 1;
    }

    fn data(&self) -> &[u8] {
        if self.heap_buf.is_null() {
            &self.inline[..self.len]
        } else {
            unsafe { core::slice::from_raw_parts(self.heap_buf, self.len) }
        }
    }

    fn data_mut(&mut self) -> &mut [u8] {
        if self.heap_buf.is_null() {
            &mut self.inline[..self.len]
        } else {
            unsafe { core::slice::from_raw_parts_mut(self.heap_buf, self.len) }
        }
    }

    /// Add to the last byte (a nonspace mark's diacritic folds into its base's).
    fn add_last(&mut self, v: u8) {
        if self.len == 0 {
            self.push(v);
        } else {
            let l = self.len - 1;
            let d = self.data_mut();
            d[l] = d[l].wrapping_add(v);
        }
    }

    /// Drop the first `n` bytes (CompareString consumes primaries as it compares them).
    fn consume(&mut self, n: usize) {
        let len = self.len;
        self.data_mut().copy_within(n..len, 0);
        self.len -= n;
    }

    fn trim_trailing(&mut self, keep: impl Fn(u8) -> bool) {
        let mut i = self.len;
        while i > 0 && !keep(self.data()[i - 1]) {
            i -= 1;
        }
        self.len = i;
    }
}

impl Drop for Key<'_> {
    fn drop(&mut self) {
        if !self.heap_buf.is_null() {
            unsafe { self.heap.free(self.heap_buf) };
        }
    }
}

/// Wine's struct sortkey_state.
struct State<'h> {
    primary: Key<'h>,
    diacritic: Key<'h>,
    case: Key<'h>,
    special: Key<'h>,
    extra: [Key<'h>; 4],
    primary_pos: usize,
}

impl<'h> State<'h> {
    fn new(heap: &'h dyn Heap, flags: u32, srclen: usize) -> Self {
        let nonspace = flags & NORM_IGNORENONSPACE == 0;
        let k = |max: usize| Key::new(heap, max);
        State {
            primary: k(srclen * 8),
            diacritic: k(if nonspace { srclen * 3 } else { 0 }),
            case: k(srclen * 3),
            special: k(srclen * 4),
            extra: [k(if nonspace { srclen } else { 0 }), k(if nonspace { srclen } else { 0 }), k(srclen), k(srclen)],
            primary_pos: 0,
        }
    }

    /// Empty every section, keeping the buffers.
    fn reset(&mut self) {
        for key in [&mut self.primary, &mut self.diacritic, &mut self.case, &mut self.special].into_iter().chain(&mut self.extra) {
            key.len = 0;
        }
        self.primary_pos = 0;
    }

    /// Whether everything below the primaries is equal. Both must be finished; `x1` and `x2`
    /// are what `finish` returned.
    fn same_details(&self, x1: bool, other: &State, x2: bool) -> bool {
        self.diacritic.data() == other.diacritic.data()
            && self.case.data() == other.case.data()
            && x1 == x2
            && (!x1 || self.extra.iter().zip(&other.extra).all(|(a, b)| a.data() == b.data()))
            && self.special.data() == other.special.data()
    }

    fn failed(&self) -> bool {
        self.primary.failed || self.diacritic.failed || self.case.failed || self.special.failed || self.extra.iter().any(|k| k.failed)
    }

    /// Wine's remove_unneeded_weights: true when the string has East Asian extra weights.
    fn finish(&mut self, sort: &Sort) -> bool {
        if sort.flags & FLAG_REVERSE_DIACRITICS != 0 {
            self.diacritic.data_mut().reverse();
        }
        self.diacritic.trim_trailing(|b| b > 2);
        self.case.trim_trailing(|b| b > 2);
        if self.extra[2].len == 0 {
            return false;
        }
        const IGNORE: [u8; 4] = [0xc4 | CASE_FULLSIZE, 0x03, 0xc4 | CASE_KATAKANA, 0xc4 | CASE_FULLWIDTH];
        for (k, ig) in self.extra.iter_mut().zip(IGNORE) {
            k.trim_trailing(|b| b != ig);
        }
        true
    }
}

struct Ctx<'s, 'a> {
    sort: &'s Sort<'a>,
    flags: u32,
    case_mask: u8,
    except: Except,
}

impl<'s, 'a> Ctx<'s, 'a> {
    fn new(sort: &'s Sort<'a>, flags: u32) -> Self {
        let mut case_mask = 0x3fu8;
        if flags & NORM_IGNORECASE != 0 {
            case_mask &= !(CASE_UPPER | CASE_SUBSCRIPT);
        }
        if flags & NORM_IGNOREWIDTH != 0 {
            case_mask &= !CASE_FULLWIDTH;
        }
        if flags & NORM_IGNOREKANATYPE != 0 {
            case_mask &= !CASE_KATAKANA;
        }
        Ctx { sort, flags, case_mask, except: sort.except(flags) }
    }

    fn w(&self, c: u16) -> W {
        self.sort.weights(c, self.except)
    }

    fn append_normal(&self, s: &mut State, mut w: W) {
        s.primary.push(w.script);
        s.primary.push(w.primary);
        if (SCRIPT_PUA_FIRST..=SCRIPT_PUA_LAST).contains(&w.script)
            || (self.sort.three_byte() && (SCRIPT_CJK_FIRST..=SCRIPT_CJK_LAST).contains(&w.script))
        {
            s.primary.push(w.diacritic);
            s.case.push(w.case);
            return;
        }
        if w.script <= SCRIPT_ARABIC && w.script != SCRIPT_HEBREW {
            if self.flags & LINGUISTIC_IGNOREDIACRITIC != 0 {
                w.diacritic = 2;
            }
            if self.flags & LINGUISTIC_IGNORECASE != 0 {
                w.case = 2;
            }
        }
        s.diacritic.push(w.diacritic);
        s.case.push(w.case);
    }

    fn append_nonspace(&self, s: &mut State, mut w: W) {
        if self.flags & LINGUISTIC_IGNOREDIACRITIC != 0 {
            w.diacritic = 2;
        }
        s.diacritic.add_last(w.diacritic);
    }

    fn append_expansion(&self, s: &mut State, w: W, is_compare: bool) {
        // Sort keys and comparison really do differ here (Wine's note).
        if is_compare {
            if w.script == SCRIPT_UNSORTABLE {
                return;
            }
            if w.script == SCRIPT_NONSPACE_MARK {
                self.append_nonspace(s, w);
                return;
            }
        }
        self.append_normal(s, w);
    }

    /// SORT_DIGITSASNUMBERS: a digit run as one number. Extra units consumed, or None when
    /// `src[0]` is in no decimal-digit block.
    fn append_digits(&self, key: &mut Key, src: &[u16]) -> Option<usize> {
        let zero = digit_zero(src[0])?;
        let mut values = [0u8; 19];
        values[0] = (src[0] - zero) as u8;
        let mut len = 1usize;
        while len < values.len() && len < src.len() {
            if src[len] < zero || src[len] > zero + 9 {
                break;
            }
            values[len] = (src[len] - zero) as u8;
            len += 1;
        }
        let lzero = values[..len].iter().position(|&v| v != 0).unwrap_or(len);
        key.push(SCRIPT_DIGIT);
        key.push(2);
        key.push((2 + len - lzero) as u8);
        let mut val = 2u8;
        for i in lzero..len {
            if (len - i) % 2 == 1 {
                key.push((val << 4).wrapping_add(values[i]).wrapping_add(2));
            } else {
                val = values[i] + 2;
            }
        }
        key.push((0xfe - lzero) as u8);
        Some(len - 1)
    }

    /// The extra weights of a kana prolonged-sound or repeat mark (primary 0 or 1), which
    /// take the preceding kana's weights. False when there is nothing to take them from.
    fn append_extra_kana(&self, s: &mut State, src: &[u16], mut pos: usize, w: &mut W) -> bool {
        let mut extra1 = 3u8;
        let mut case_weight = w.case;
        if w.primary <= 1 {
            let mut found = false;
            while pos > 0 {
                pos -= 1;
                let mut prev = self.w(src[pos]);
                if prev.script == SCRIPT_UNSORTABLE || prev.script == SCRIPT_NONSPACE_MARK {
                    continue;
                }
                if prev.script == SCRIPT_EXPANSION {
                    return false;
                }
                if prev.script != SCRIPT_EASTASIA_SPECIAL {
                    *w = prev;
                    return true;
                }
                if prev.primary <= 1 {
                    continue;
                }
                case_weight = prev.case & self.case_mask;
                if w.primary == 1 {
                    // Prolonged sound mark.
                    prev.primary &= 0x87;
                    case_weight &= !CASE_FULLWIDTH;
                    case_weight |= w.case & CASE_FULLWIDTH;
                }
                extra1 = 4 + w.primary;
                w.primary = prev.primary;
                found = true;
                break;
            }
            if !found {
                return false;
            }
        }
        s.extra[0].push(0xc4 | (case_weight & CASE_FULLSIZE));
        s.extra[1].push(extra1);
        s.extra[2].push(0xc4 | (case_weight & CASE_KATAKANA));
        s.extra[3].push(0xc4 | (case_weight & CASE_FULLWIDTH));
        w.script = SCRIPT_KANA;
        true
    }

    /// A conjoining Jamo sequence: old Hangul sorts as the syllable JAMOSORT composes it to,
    /// plus its jamo weights; modern Jamo use only the leading unit here. Extra units consumed.
    fn append_hangul(&self, key: &mut Key, src: &[u16]) -> usize {
        const SBASE: u32 = 0xac00;
        const VCOUNT: u32 = 21;
        const TCOUNT: u32 = 28;
        let nls = &self.sort.nls;
        let mut leading = 0x115f - 0x1100usize; // leading filler
        let mut vowel = 0x1160 - 0x1100usize; // vowel filler
        let mut trailing: Option<usize> = None;
        let mut pos = 0usize;
        let c = |i: usize| src[i] as usize;

        if (0x1100..=0x115f).contains(&c(pos)) {
            leading = c(pos) - 0x1100;
            pos += 1;
        } else if (0xa960..=0xa97c).contains(&c(pos)) {
            leading = c(pos) - (0xa960 - 0x100);
            pos += 1;
        }
        if src.len() > pos {
            if (0x1160..=0x11a7).contains(&c(pos)) {
                vowel = c(pos) - 0x1100;
                pos += 1;
            } else if (0xd7b0..=0xd7c6).contains(&c(pos)) {
                vowel = c(pos) - (0xd7b0 - 0x11d);
                pos += 1;
            }
        }
        if src.len() > pos {
            if (0x11a8..=0x11ff).contains(&c(pos)) {
                trailing = Some(c(pos) - 0x1100);
                pos += 1;
            } else if (0xd7cb..=0xd7fb).contains(&c(pos)) {
                trailing = Some(c(pos) - (0xd7cb - 0x134));
                pos += 1;
            }
        }
        let (jl, jv) = (nls.jamo(leading), nls.jamo(vowel));
        let jt = trailing.map(|t| nls.jamo(t));
        if jl[0] == 0 && jv[0] == 0 && jt.is_none_or(|t| t[0] == 0) {
            // Not old Hangul: only the leading unit; the vowel and trailing come next.
            pos = 1;
            vowel = 0x1160 - 0x1100;
            trailing = None;
        }
        let (jv, jt) = (nls.jamo(vowel), trailing.map(|t| nls.jamo(t)));
        let leading_off = jl[1].max(jv[1]) as u32;
        let vowel_off = jl[2].max(jv[2]) as u32;
        let mut trailing_off = jl[3].max(jv[3]) as u32;
        if let Some(t) = jt {
            trailing_off = trailing_off.max(t[3] as u32);
        }
        let mut composed = SBASE + (leading_off * VCOUNT + vowel_off) * TCOUNT + trailing_off;
        let mut filler_mask = 0u8;
        if leading == 0x115f - 0x1100 || vowel == 0x1160 - 0x1100 {
            filler_mask = 0x80;
            composed -= 1;
        }
        if composed < SBASE {
            composed = 0x3260;
        }
        let w = self.w(composed as u16);
        key.push(w.script);
        key.push(w.primary);
        key.push(0xff);
        key.push(jl[4] | filler_mask);
        key.push(0xff);
        key.push(jv[4]);
        key.push(0xff);
        key.push(jt.map_or(2, |t| t[4]));
        pos - 1
    }

    /// Wine's append_weights: the weights of the element at `src[pos]`; units consumed.
    fn append(&self, src: &[u16], pos: usize, s: &mut State, is_compare: bool) -> usize {
        let mut w = self.w(src[pos]);
        let mut idx = w.expansion_index();
        let mut ret = 1usize;
        if let Some((k, extra)) = self.sort.compression(&src[pos..]) {
            w = W::from(k);
            ret += extra;
        }
        w.case &= self.case_mask;

        match w.script {
            SCRIPT_UNSORTABLE => {}
            SCRIPT_NONSPACE_MARK => self.append_nonspace(s, w),
            SCRIPT_EXPANSION => {
                let mut depth = 0;
                while w.script == SCRIPT_EXPANSION {
                    let Some((first, second)) = self.sort.nls.expansion(idx) else { return ret };
                    depth += 1;
                    if depth > MAX_EXPANSION_DEPTH {
                        return ret;
                    }
                    let mut a = self.w(first);
                    a.case &= self.case_mask;
                    self.append_expansion(s, a, is_compare);
                    w = self.w(second);
                    idx = w.expansion_index();
                    w.case &= self.case_mask;
                }
                self.append_expansion(s, w, is_compare);
            }
            SCRIPT_EASTASIA_SPECIAL => {
                if !self.append_extra_kana(s, src, pos, &mut w) {
                    s.primary.push(0xff);
                    s.primary.push(0xff);
                } else {
                    w.case = 2;
                    self.append_normal(s, w);
                }
            }
            SCRIPT_JAMO_SPECIAL => {
                ret += self.append_hangul(&mut s.primary, &src[pos..]);
                s.diacritic.push(2);
                s.case.push(2);
            }
            SCRIPT_EXTENSION_A => {
                s.primary.push(0xfd);
                s.primary.push(0xff);
                s.primary.push(w.primary);
                s.primary.push(w.diacritic);
                s.diacritic.push(2);
                s.case.push(2);
            }
            SCRIPT_PUNCTUATION if self.flags & NORM_IGNORESYMBOLS == 0 && self.flags & SORT_STRINGSORT == 0 => {
                // Word sort: punctuation is weighed last, by (negated) position.
                let len = (-(((s.primary.len + s.primary_pos) / 2) as i32) - 1) as i16;
                if self.flags & LINGUISTIC_IGNORECASE != 0 {
                    w.case = 2;
                }
                if self.flags & LINGUISTIC_IGNOREDIACRITIC != 0 {
                    w.diacritic = 2;
                }
                s.special.push((len >> 8) as u8);
                s.special.push(len as u8);
                s.special.push(w.primary);
                s.special.push(w.case | (w.diacritic << 3));
            }
            SCRIPT_PUNCTUATION..=SCRIPT_SYMBOL_6 => {
                if self.flags & NORM_IGNORESYMBOLS == 0 {
                    s.primary.push(w.script);
                    s.primary.push(w.primary);
                    s.diacritic.push(w.diacritic);
                    s.case.push(w.case);
                }
            }
            SCRIPT_DIGIT if self.flags & SORT_DIGITSASNUMBERS != 0 => match self.append_digits(&mut s.primary, &src[pos..]) {
                Some(extra) => {
                    ret += extra;
                    s.diacritic.push(w.diacritic);
                    s.case.push(w.case);
                }
                None => self.append_normal(s, w),
            },
            _ => self.append_normal(s, w),
        }
        ret
    }
}

const _: () = assert!(SCRIPT_SYMBOL_1 == SCRIPT_PUNCTUATION + 1);

/// The zero of the decimal-digit block holding `ch`.
fn digit_zero(ch: u16) -> Option<u16> {
    const ZEROES: [u16; 28] = [
        0x0030, 0x0660, 0x06f0, 0x0966, 0x09e6, 0x0a66, 0x0ae6, 0x0b66, 0x0be6, 0x0c66, 0x0ce6, 0x0d66, 0x0e50, 0x0ed0, 0x0f20, 0x1040, 0x1090,
        0x17e0, 0x1810, 0x1946, 0x1bb0, 0x1c40, 0x1c50, 0xa620, 0xa8d0, 0xa900, 0xaa50, 0xff10,
    ];
    ZEROES.iter().copied().find(|&z| z <= ch && ch <= z + 9)
}

/// Wine's put_sortkey: a section and its terminator go in only if both fit.
fn put(dst: &mut [u8], pos: usize, key: &[u8], terminator: u8) -> usize {
    if dst.len() > pos + key.len() {
        dst[pos..pos + key.len()].copy_from_slice(key);
        dst[pos + key.len()] = terminator;
    }
    pos + key.len() + 1
}

fn compare_keys(a: &Key, b: &Key, shorter_wins: bool) -> i32 {
    match a.data().cmp(b.data()) {
        // Byte order first; on a common prefix the length decides, as Wine's memcmp + len.
        core::cmp::Ordering::Equal => 0,
        _ => {
            let n = a.len.min(b.len);
            match a.data()[..n].cmp(&b.data()[..n]) {
                core::cmp::Ordering::Less => -1,
                core::cmp::Ordering::Greater => 1,
                core::cmp::Ordering::Equal => {
                    let d = a.len as i32 - b.len as i32;
                    if shorter_wins {
                        -d
                    } else {
                        d
                    }
                }
            }
        }
    }
}

impl<'a> Sort<'a> {
    /// LCMAP_SORTKEY. An empty `dst` asks for the size. A key that does not fit leaves the
    /// sections that did in `dst` and returns InsufficientBuffer, as Windows does.
    pub fn sort_key(&self, heap: &dyn Heap, flags: u32, src: &[u16], dst: &mut [u8]) -> Result<usize, Error> {
        let cx = Ctx::new(self, flags);
        let mut s = State::new(heap, flags, src.len());
        let mut pos = 0;
        while pos < src.len() {
            pos += cx.append(src, pos, &mut s, false);
        }
        if s.failed() {
            return Err(Error::NoMemory);
        }
        let have_extra = s.finish(self);
        let mut ret = 0;
        ret = put(dst, ret, s.primary.data(), 0x01);
        ret = put(dst, ret, s.diacritic.data(), 0x01);
        ret = put(dst, ret, s.case.data(), 0x01);
        if have_extra {
            ret = put(dst, ret, s.extra[0].data(), 0xff);
            ret = put(dst, ret, s.extra[1].data(), 0x02);
            ret = put(dst, ret, s.extra[2].data(), 0xff);
            ret = put(dst, ret, s.extra[3].data(), 0xff);
        }
        if dst.len() > ret {
            dst[ret] = 0x01;
        }
        ret += 1;
        ret = put(dst, ret, s.special.data(), 0);
        if !dst.is_empty() && dst.len() < ret {
            return Err(Error::InsufficientBuffer);
        }
        Ok(ret)
    }

    /// CompareString: <0, 0 or >0. Primaries are produced and compared in step, so a
    /// difference stops the walk there: Wine's test puts a guard page right after one.
    pub fn compare(&self, heap: &dyn Heap, flags: u32, s1: &[u16], s2: &[u16]) -> Result<i32, Error> {
        let cx = Ctx::new(self, flags);
        let mut a = State::new(heap, flags, s1.len());
        let mut b = State::new(heap, flags, s2.len());
        let (mut p1, mut p2) = (0usize, 0usize);
        let ret = 'done: {
            while p1 < s1.len() || p2 < s2.len() {
                while p1 < s1.len() && a.primary.len == 0 {
                    p1 += cx.append(s1, p1, &mut a, true);
                }
                while p2 < s2.len() && b.primary.len == 0 {
                    p2 += cx.append(s2, p2, &mut b, true);
                }
                let len = a.primary.len.min(b.primary.len);
                if len == 0 {
                    break;
                }
                match a.primary.data()[..len].cmp(&b.primary.data()[..len]) {
                    core::cmp::Ordering::Less => break 'done -1,
                    core::cmp::Ordering::Greater => break 'done 1,
                    core::cmp::Ordering::Equal => {}
                }
                a.primary.consume(len);
                b.primary.consume(len);
                a.primary_pos += len;
                b.primary_pos += len;
            }
            let d = a.primary.len as i32 - b.primary.len as i32;
            if d != 0 {
                break 'done d;
            }
            let (x1, x2) = (a.finish(self), b.finish(self));
            let r = compare_keys(&a.diacritic, &b.diacritic, false);
            if r != 0 {
                break 'done r;
            }
            let r = compare_keys(&a.case, &b.case, false);
            if r != 0 {
                break 'done r;
            }
            if x1 && x2 {
                for i in 0..4 {
                    let r = compare_keys(&a.extra[i], &b.extra[i], i != 1);
                    if r != 0 {
                        break 'done r;
                    }
                }
            } else if x1 != x2 {
                break 'done x1 as i32 - x2 as i32;
            }
            compare_keys(&a.special, &b.special, false)
        };
        if a.failed() || b.failed() {
            return Err(Error::NoMemory);
        }
        Ok(ret.signum())
    }

    /// FindNLSString (Wine's find_substring): where in `src` a run equal to `value` starts, and
    /// how many units it covers. Without FIND_FROMSTART or FIND_STARTSWITH the last one wins.
    /// For each start the run grows a unit at a time until its primaries are the value's; the
    /// other levels then decide, and a longer run gets its turn when they differ (a combining
    /// mark after the last base character changes only those).
    pub fn find(&self, heap: &dyn Heap, flags: u32, src: &[u16], value: &[u16]) -> Result<Option<(usize, usize)>, Error> {
        let cx = Ctx::new(self, flags);
        let mut wanted = State::new(heap, flags, value.len());
        let mut pos = 0;
        while pos < value.len() {
            pos += cx.append(value, pos, &mut wanted, true);
        }
        let wanted_extra = wanted.finish(self);
        let mut s = State::new(heap, flags, src.len());
        let mut found = None;
        for start in 0..src.len() {
            s.reset();
            let mut pos = start;
            'grow: for end in start + 1..=src.len() {
                while pos < end && s.primary_pos <= wanted.primary.len {
                    while pos < end && s.primary.len == 0 {
                        pos += cx.append(src, pos, &mut s, true);
                    }
                    if !wanted.primary.data()[s.primary_pos..].starts_with(s.primary.data()) {
                        break 'grow;
                    }
                    s.primary_pos += s.primary.len;
                    s.primary.len = 0;
                }
                if s.primary_pos < wanted.primary.len {
                    continue;
                }
                let extra = s.finish(self);
                if s.same_details(extra, &wanted, wanted_extra) {
                    found = Some((start, pos - start));
                    break;
                }
                s.reset();
                pos = start;
            }
            if flags & FIND_STARTSWITH != 0 || (flags & FIND_FROMSTART != 0 && found.is_some()) {
                break;
            }
        }
        if s.failed() || wanted.failed() {
            return Err(Error::NoMemory);
        }
        Ok(found.filter(|(at, len)| flags & FIND_ENDSWITH == 0 || at + len == src.len()))
    }
}

#[cfg(test)]
mod tests;
