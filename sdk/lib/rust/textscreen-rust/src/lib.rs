//! The character cells of a text screen: what blue.sys writes to for every console call.
//!
//! A cell is two bytes, the character and its attribute, as in VGA text memory. [`Screen`] is
//! the only code that writes them, and it clips each write to the memory it was given, whatever
//! position, length or size a caller asks for.
//!
//! No kernel calls, so the tests run on the host.
#![cfg_attr(not(test), no_std)]

mod paint;
pub use paint::{Font, Mode, Painter, Unusable, FONT_437, NOT_SHOWN};

const TAB_WIDTH: usize = 8;
const BLANK: u8 = b' ';

/// Which byte of each cell a call is about.
#[derive(Clone, Copy)]
pub enum Part {
    Character = 0,
    Attribute = 1,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cursor {
    pub x: usize,
    pub y: usize,
}

pub struct Screen {
    memory: *mut u8,
    columns: usize,
    rows: usize,
}

impl Screen {
    /// A screen of `columns` by `rows` in the `size` bytes at `memory`; rows that don't fit are
    /// left out. `None` if not even one does.
    ///
    /// # Safety
    /// `memory` must be valid for reads and writes of `size` bytes as long as the screen is used.
    pub unsafe fn new(memory: *mut u8, size: usize, columns: usize, rows: usize) -> Option<Self> {
        let row = columns.checked_mul(2)?;
        let rows = rows.min(size.checked_div(row)?);
        (!memory.is_null() && rows != 0).then_some(Screen {
            memory,
            columns,
            rows,
        })
    }

    pub fn cells(&self) -> usize {
        self.columns * self.rows
    }

    /// The number of the cell at `x`, `y`, if it is on the screen.
    fn cell(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        (x < self.columns && y < self.rows).then(|| y * self.columns + x)
    }

    fn set(&mut self, cell: usize, part: Part, value: u8) {
        if cell < self.cells() {
            // SAFETY: the cell is inside the `columns * rows * 2` bytes `new` was promised.
            unsafe {
                self.memory
                    .add(cell * 2 + part as usize)
                    .write_volatile(value)
            }
        }
    }

    fn get(&self, cell: usize, part: Part) -> u8 {
        assert!(cell < self.cells());
        // SAFETY: as in `set`.
        unsafe { self.memory.add(cell * 2 + part as usize).read_volatile() }
    }

    /// A cell as VGA text memory has it: the character, and the attribute above it.
    pub fn cell_at(&self, cell: usize) -> u16 {
        u16::from_le_bytes([
            self.get(cell, Part::Character),
            self.get(cell, Part::Attribute),
        ])
    }

    /// Writes `value(0)`, `value(1)`... to up to `count` cells from `x`, `y` on, and returns how
    /// many there were before the end of the screen.
    pub fn write(
        &mut self,
        (x, y): (i32, i32),
        part: Part,
        count: usize,
        mut value: impl FnMut(usize) -> u8,
    ) -> usize {
        let Some(first) = self.cell(x, y) else {
            return 0;
        };
        let count = count.min(self.cells() - first);
        for i in 0..count {
            self.set(first + i, part, value(i));
        }
        count
    }

    /// Gives `take` up to `count` cells from `x`, `y` on, and returns how many there were.
    pub fn read(
        &self,
        (x, y): (i32, i32),
        part: Part,
        count: usize,
        mut take: impl FnMut(usize, u8),
    ) -> usize {
        let Some(first) = self.cell(x, y) else {
            return 0;
        };
        let count = count.min(self.cells() - first);
        for i in 0..count {
            take(i, self.get(first + i, part));
        }
        count
    }

    /// Writes a rectangle, `source` giving its bytes row by row, character then attribute.
    /// Writes nothing if any of it is off the screen.
    pub fn draw(
        &mut self,
        (x, y): (i32, i32),
        (width, height): (usize, usize),
        mut source: impl FnMut(usize) -> u8,
    ) {
        let Some(first) = self.cell(x, y) else { return };
        if width > self.columns - first % self.columns || height > self.rows - first / self.columns
        {
            return;
        }
        for i in 0..width * height {
            let cell = first + i / width * self.columns + i % width;
            self.set(cell, Part::Character, source(i * 2));
            self.set(cell, Part::Attribute, source(i * 2 + 1));
        }
    }

    /// Raw output: `length` bytes of cells from the cursor on. Returns the cursor after them.
    pub fn write_raw(
        &mut self,
        cursor: Cursor,
        length: usize,
        mut source: impl FnMut(usize) -> u8,
    ) -> Cursor {
        let first = cursor
            .y
            .saturating_mul(self.columns)
            .saturating_add(cursor.x);
        let room = self.cells().saturating_sub(first) * 2;
        for i in 0..length.min(room) {
            let part = if i % 2 == 0 {
                Part::Character
            } else {
                Part::Attribute
            };
            self.set(first + i / 2, part, source(i));
        }
        let end = first.saturating_add(length / 2);
        Cursor {
            x: end % self.columns,
            y: (end / self.columns).min(self.rows - 1),
        }
    }

    /// Processed output of one character: moves the cursor, and scrolls at the bottom.
    pub fn write_processed(&mut self, cursor: Cursor, attribute: u8, character: u8) -> Cursor {
        let Cursor { x, y } = cursor;
        let mut x = x.min(self.columns - 1);
        let mut y = y.min(self.rows - 1);
        match character {
            b'\x08' => {
                if x > 0 {
                    x -= 1;
                } else if y > 0 {
                    y -= 1;
                    x = self.columns - 1;
                }
                self.put(x, y, attribute, BLANK);
            }
            b'\n' => {
                x = 0;
                y += 1;
            }
            b'\r' => x = 0,
            b'\t' => {
                // To the next tab stop, or the start of the next line.
                let stop = (x / TAB_WIDTH + 1) * TAB_WIDTH;
                for column in x..stop.min(self.columns) {
                    self.set(y * self.columns + column, Part::Character, BLANK);
                }
                x = stop;
            }
            _ => {
                self.put(x, y, attribute, character);
                x += 1;
            }
        }
        if x >= self.columns {
            x = 0;
            y += 1;
        }
        if y >= self.rows {
            self.scroll(attribute);
            y = self.rows - 1;
        }
        Cursor { x, y }
    }

    fn put(&mut self, x: usize, y: usize, attribute: u8, character: u8) {
        self.set(y * self.columns + x, Part::Character, character);
        self.set(y * self.columns + x, Part::Attribute, attribute);
    }

    /// Moves everything up one row and blanks the last.
    fn scroll(&mut self, attribute: u8) {
        for cell in self.columns..self.cells() {
            for part in [Part::Character, Part::Attribute] {
                let value = self.get(cell, part);
                self.set(cell - self.columns, part, value);
            }
        }
        for x in 0..self.columns {
            self.put(x, self.rows - 1, attribute, BLANK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GUARD_BYTES: usize = 64;
    const UNTOUCHED: u8 = 0xEE;

    /// Screen memory with guard bytes on both sides, checked when it is dropped.
    struct Memory(Vec<u8>);

    impl Memory {
        fn new(size: usize) -> Self {
            Memory(vec![UNTOUCHED; size + 2 * GUARD_BYTES])
        }
        fn screen(&mut self, columns: usize, rows: usize) -> Screen {
            let size = self.0.len() - 2 * GUARD_BYTES;
            unsafe {
                Screen::new(self.0.as_mut_ptr().add(GUARD_BYTES), size, columns, rows).unwrap()
            }
        }
        fn characters(&self) -> String {
            let cells = &self.0[GUARD_BYTES..self.0.len() - GUARD_BYTES];
            cells
                .chunks(2)
                .map(|c| if c[0] == UNTOUCHED { '.' } else { c[0] as char })
                .collect()
        }
    }

    impl Drop for Memory {
        fn drop(&mut self) {
            let end = self.0.len() - GUARD_BYTES;
            let guards = self.0[..GUARD_BYTES].iter().chain(&self.0[end..]);
            assert!(
                guards.copied().all(|b| b == UNTOUCHED),
                "written outside the screen"
            );
        }
    }

    const POSITIONS: [i32; 9] = [i32::MIN, -32768, -1, 0, 3, 4, 159, 32767, i32::MAX];
    const LENGTHS: [usize; 7] = [0, 1, 7, 8, 9, 100, 70_000];

    #[test]
    fn no_call_writes_outside_the_memory() {
        // The size claimed is right, too large in one or both directions, and enormous.
        for (columns, rows) in [(4, 3), (4, 800), (12, 1), (3, 5), (1, 65535)] {
            let mut memory = Memory::new(4 * 3 * 2);
            let mut screen = memory.screen(columns, rows);
            for x in POSITIONS {
                for y in POSITIONS {
                    for n in LENGTHS {
                        screen.write((x, y), Part::Character, n, |_| 1);
                        screen.write((x, y), Part::Attribute, n, |_| 2);
                        screen.read((x, y), Part::Attribute, n, |_, _| ());
                        for m in [0, 1, 3, 65535] {
                            screen.draw((x, y), (n, m), |_| 3);
                        }
                    }
                }
            }
            for x in [0, 3, 159, 65535] {
                for y in [0, 2, 799, 65535] {
                    for n in LENGTHS {
                        screen.write_raw(Cursor { x, y }, n, |_| 4);
                    }
                    for c in 0..=255 {
                        let after = screen.write_processed(Cursor { x, y }, 5, c);
                        assert!(after.x < screen.columns && after.y < screen.rows);
                    }
                }
            }
        }
    }

    #[test]
    fn a_screen_needs_room_for_one_row() {
        let mut byte = [0u8; 8];
        let p = byte.as_mut_ptr();
        unsafe {
            assert!(Screen::new(p, 7, 4, 1).is_none());
            assert!(Screen::new(p, 8, 0, 1).is_none());
            assert!(Screen::new(p, 8, 4, 0).is_none());
            assert!(Screen::new(p, 8, usize::MAX, 1).is_none());
            assert!(Screen::new(core::ptr::null_mut(), 8, 4, 1).is_none());
            assert_eq!(Screen::new(p, 8, 4, 50).unwrap().rows, 1);
        }
    }

    #[test]
    fn writes_count_what_fits() {
        let mut memory = Memory::new(24);
        let mut screen = memory.screen(4, 3);
        assert_eq!(
            screen.write((2, 1), Part::Character, 3, |i| b'a' + i as u8),
            3
        );
        assert_eq!(screen.write((3, 2), Part::Character, 9, |_| b'z'), 1);
        assert_eq!(screen.write((4, 0), Part::Character, 1, |_| b'!'), 0);
        let mut seen = Vec::new();
        assert_eq!(
            screen.read((2, 1), Part::Character, 3, |_, c| seen.push(c)),
            3
        );
        assert_eq!(seen, b"abc");
        assert_eq!(memory.characters(), "......abc..z");
    }

    #[test]
    fn a_rectangle_is_drawn_whole_or_not_at_all() {
        let mut memory = Memory::new(24);
        let mut screen = memory.screen(4, 3);
        screen.draw((3, 0), (2, 1), |_| b'!');
        screen.draw((0, 2), (1, 2), |_| b'!');
        screen.draw((1, 1), (2, 2), |i| b'a' + i as u8 / 2);
        assert_eq!(memory.characters(), ".....ab..cd.");
    }

    #[test]
    fn raw_output_moves_the_cursor() {
        let mut memory = Memory::new(24);
        let mut screen = memory.screen(4, 3);
        let after = screen.write_raw(Cursor { x: 3, y: 0 }, 4, |i| b"a1b2"[i]);
        assert_eq!(after, Cursor { x: 1, y: 1 });
        assert_eq!(screen.write_raw(after, 1000, |_| b'z').y, 2);
        assert_eq!(memory.characters(), "...abzzzzzzz");
    }

    #[test]
    fn processed_output() {
        let mut memory = Memory::new(8 * 2 * 3);
        let mut screen = memory.screen(8, 3);
        let mut cursor = Cursor { x: 0, y: 0 };
        for &c in b"one\r\ntwo\tx\x08\n34567890a" {
            cursor = screen.write_processed(cursor, 7, c);
        }
        // The tab filled row 1 and went to row 2, where x was wiped; the newline scrolled one
        // row, the full row of digits another.
        assert_eq!(cursor, Cursor { x: 1, y: 2 });
        assert_eq!(memory.characters(), " .......34567890a       ");
    }
}
