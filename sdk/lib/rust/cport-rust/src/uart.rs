//! NS16550, byte-wide registers with unit stride. A port number is an
//! integer, never a Rust allocation. MMIO retains the mapping's provenance.
#![deny(unsafe_op_in_unsafe_fn)]
use core::marker::PhantomData;

// Offsets 0 and 1 select the divisor latches while DLAB is set. Separate
// read and write sets keep status registers out of the write interface.
#[repr(u8)]
pub enum Read {
    Receive = 0,
    LineControl = 3,
    ModemControl = 4,
    LineStatus = 5,
    ModemStatus = 6,
    Scratch = 7,
}

#[repr(u8)]
pub enum Write {
    TransmitOrDivisorLow = 0,
    InterruptOrDivisorHigh = 1,
    FifoControl = 2,
    LineControl = 3,
    ModemControl = 4,
    Scratch = 7,
}

pub struct Bank<'io, const PORT: bool> {
    base: *mut u8,
    _scope: PhantomData<&'io mut ()>,
}

pub type Uart<'io> = Bank<'io, { cfg!(any(target_arch = "x86", target_arch = "x86_64")) }>;

impl<const PORT: bool> Bank<'_, PORT> {
    pub fn valid_base(address: usize) -> bool {
        let limit = if PORT { u16::MAX as usize } else { usize::MAX };
        address != 0 && address <= limit - 7
    }

    /// # Safety
    /// Supply the correct bus and permission to access all eight registers
    /// throughout the callback. Serialize against other programming of the
    /// UART. For MMIO supply a live, device-ordered mapping suitable for
    /// volatile byte accesses. These operations do not synchronize DMA.
    #[inline]
    pub unsafe fn with<R>(base: *mut u8, f: impl for<'a> FnOnce(Bank<'a, PORT>) -> R) -> Option<R> {
        if !Self::valid_base(base.addr())
            || (PORT && !cfg!(any(target_arch = "x86", target_arch = "x86_64")))
        {
            return None;
        }
        Some(f(Bank {
            base,
            _scope: PhantomData,
        }))
    }

    #[inline]
    pub fn read(&mut self, reg: Read) -> u8 {
        let offset = reg as usize;
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        if PORT {
            let port = (self.base.addr() + offset) as u16;
            let value: u8;
            // SAFETY: authorized at entry, offset and port width bounded.
            unsafe {
                core::arch::asm!("in al, dx", out("al") value, in("dx") port, options(nostack,preserves_flags))
            };
            return value;
        }
        // SAFETY: one volatile read within the device mapping.
        unsafe { self.base.wrapping_add(offset).read_volatile() }
    }

    #[inline]
    pub fn write(&mut self, reg: Write, value: u8) {
        let offset = reg as usize;
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        if PORT {
            let port = (self.base.addr() + offset) as u16;
            // SAFETY: same port authorization and bounds as read.
            unsafe {
                core::arch::asm!("out dx, al",in("dx") port,in("al") value, options(nostack,preserves_flags))
            };
            return;
        }
        // SAFETY: one volatile write within the device mapping.
        unsafe { self.base.wrapping_add(offset).write_volatile(value) }
    }
}
