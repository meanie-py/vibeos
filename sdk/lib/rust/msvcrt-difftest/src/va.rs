//! The flat `va_list` the harness hands both sides: the Windows target's own layout.
//!
//! Windows' `va_list` is a `char *` over the spilled arguments, each in a slot rounded up to
//! the pointer width: 8 bytes everywhere on x64/aarch64, and on i386 4 for an `int` or a
//! pointer, 8 for an `__int64` or a `double`. The subject reads it with msvcrt-crt-rust's
//! `printf::va_next` (`VA_SLOT`), the flat reference with refstub_printf's `va_arg`, and both
//! round the same way. This is the one packer: four copies of `Vec<u64>` one-slot-per-arg
//! packing were right on x86-64 only, and on i686 put every argument after the first
//! `int` or pointer 4 bytes late (`_vwspawnle` lost its envp; the printf suites read garbage).

/// Slot granularity, as the target's `va_arg` rounds it.
pub const SLOT: usize = core::mem::size_of::<usize>();

#[derive(Default)]
pub struct VaPack(Vec<u8>);

impl VaPack {
    pub fn new() -> Self {
        Self::default()
    }
    fn put(&mut self, bytes: &[u8]) -> &mut Self {
        self.0.extend_from_slice(bytes);
        self.0.resize(self.0.len().div_ceil(SLOT) * SLOT, 0);
        self
    }
    pub fn int(&mut self, v: i32) -> &mut Self {
        self.put(&v.to_le_bytes())
    }
    pub fn i64(&mut self, v: i64) -> &mut Self {
        self.put(&v.to_le_bytes())
    }
    pub fn f64(&mut self, v: f64) -> &mut Self {
        self.put(&v.to_bits().to_le_bytes())
    }
    /// A pointer argument. Takes the address as `u64` so fixtures can spell sentinel
    /// pointers once for every target; on i386 the high half must be zero.
    pub fn ptr(&mut self, p: u64) -> &mut Self {
        let p = usize::try_from(p).expect("pointer argument wider than the target's pointer");
        self.put(&p.to_le_bytes())
    }
    /// The packed area plus 32 bytes of zero slack (an engine that over-reads finds zeros,
    /// not the harness's stack), in `u64`s so the base is 8-aligned for `*(T *)` reads.
    pub fn finish(&self) -> Vec<u64> {
        let mut bytes = self.0.clone();
        bytes.resize(bytes.len().div_ceil(8) * 8 + 32, 0);
        bytes.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect()
    }
}
