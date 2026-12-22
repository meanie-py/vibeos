//! NS16550, byte-wide registers with unit stride. A port number is an
//! integer, never a Rust allocation. MMIO retains the mapping's provenance.
#![deny(unsafe_op_in_unsafe_fn)]
use core::marker::PhantomData;

// Offsets 0 and 1 select the divisor latches while DLAB is set. Separate
// read and write sets keep status registers out of the write interface.
#[repr(u8)]
pub enum Read {
    Receive = 0,
    InterruptEnableOrDivisorHigh = 1,
    InterruptIdentification = 2,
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

impl Bank<'_, true> {
    /// Validate a PnP port resource before converting its physical start
    /// to the 16-bit port number used by the x86 IN and OUT instructions.
    pub(crate) fn assigned_port(start: i64, length: u32) -> Option<u16> {
        let base = u16::try_from(start).ok()?;
        (length >= 8 && Self::valid_base(usize::from(base))).then_some(base)
    }
}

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

#[cfg(test)]
#[test]
fn serial_assignment_and_interrupt_offsets() {
    let check = Bank::<true>::assigned_port;
    assert_eq!(check(0x3f8, 8), Some(0x3f8));
    assert_eq!(check(0x3f8, 7), None);
    assert_eq!(check(0, 8), None);
    assert_eq!(check(0xfff8, 8), Some(0xfff8));
    assert_eq!(check(0xfff9, 8), None);
    assert_eq!(check(0x1_0000_03f8, 8), None);
    assert_eq!(check(-1, 8), None);

    // SAFETY: use an eight-byte host array for the volatile operations.
    // No privileged instructions are executed.
    let mut bytes = [0u8; 8];
    bytes[1] = 0x12;
    bytes[2] = 0x34;
    unsafe {
        Bank::<false>::with(bytes.as_mut_ptr(), |mut bank| {
            assert_eq!(bank.read(Read::InterruptEnableOrDivisorHigh), 0x12);
            assert_eq!(bank.read(Read::InterruptIdentification), 0x34);
        })
        .unwrap();
    }
}

#[cfg(kani)]
#[kani::proof]
fn assigned_uart_uses_full_width() {
    let (start, length): (i64, u32) = kani::any();
    let port = Bank::<true>::assigned_port(start, length);
    let valid = start > 0 && start <= i64::from(u16::MAX) - 7 && length >= 8;
    assert_eq!(port.is_some(), valid);
    if let Some(base) = port {
        assert_eq!(i64::from(base), start);
    }
}
