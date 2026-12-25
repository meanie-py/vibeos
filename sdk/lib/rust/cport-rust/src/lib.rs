//! Rust translation of `sdk/lib/cportlib/cport.c` — the ReactOS ComPort
//! serial library (NS16550 UART) used by KDCOM, INIT (ntoskrnl) and FREELDR.
//!
//! Faithful port of the C: same Microsoft-documented init/probe sequence
//! (see the C comments — "Do not change this code to improve it"). The only
//! substrate is `READ_PORT_UCHAR`/`WRITE_PORT_UCHAR` (ddk/ioaccess.h): on
//! x86 those are `__inbyte`/`__outbyte` port I/O (the PUCHAR "Address" is a
//! port number cast to a pointer), and on arm64 they fall back to
//! `READ/WRITE_REGISTER_UCHAR` (MMIO at the address). The UART bank checks the entire address
//! window before any I/O and keeps integer ports separate from mappings.
//!
//! crate-type = staticlib → `libcport_rust.a`; the `#[no_mangle] extern
//! "system"` NTAPI exports (`Cp*`) replace the C `cport.o` in the `cportlib`
//! target (cohabitation). `extern "system"` = stdcall (`_Cp…@N`) on i386,
//! cdecl on amd64/arm64 — matching the C NTAPI ABI per arch.

#![no_std]
#![allow(non_snake_case, non_upper_case_globals)]

use core::sync::atomic::{AtomicU8, Ordering};

mod uart;
use uart::{Read, Uart, Write};

const CLOCK_RATE: u32 = 115200;

// FIFO control
const SERIAL_FCR_DISABLE: u8 = 0x00;
const SERIAL_FCR_ENABLE: u8 = 0x01;
const SERIAL_FCR_RCVR_RESET: u8 = 0x02;
const SERIAL_FCR_TXMT_RESET: u8 = 0x04;
// Line control
const SERIAL_LCR_DLAB: u8 = 0x80;
const SERIAL_8_DATA: u8 = 0x03;
const SERIAL_1_STOP: u8 = 0x00;
const SERIAL_NONE_PARITY: u8 = 0x00;
// Modem control
const SERIAL_MCR_DTR: u8 = 0x01;
const SERIAL_MCR_RTS: u8 = 0x02;
const SERIAL_MCR_OUT1: u8 = 0x04;
const SERIAL_MCR_OUT2: u8 = 0x08;
const SERIAL_MCR_LOOP: u8 = 0x10;
// Line status
const SERIAL_LSR_DR: u8 = 0x01;
const SERIAL_LSR_PE: u8 = 0x04;
const SERIAL_LSR_FE: u8 = 0x08;
const SERIAL_LSR_OE: u8 = 0x02;
const SERIAL_LSR_THRE: u8 = 0x20;
// Modem status
const SERIAL_MSR_CTS: u8 = 0x10;
const SERIAL_MSR_DSR: u8 = 0x20;
const SERIAL_MSR_RI: u8 = 0x40;
const SERIAL_MSR_DCD: u8 = 0x80;

// cportlib.h
const CP_GET_SUCCESS: u16 = 0;
const CP_GET_NODATA: u16 = 1;
const CP_GET_ERROR: u16 = 2;
const CPPORT_FLAG_MODEM_CONTROL: u16 = 0x02;

const STATUS_SUCCESS: i32 = 0;
const STATUS_INVALID_PARAMETER: i32 = 0xC000000Du32 as i32;
const STATUS_NOT_FOUND: i32 = 0xC0000225u32 as i32;

const TIMEOUT_COUNT: u32 = 1024 * 200;

/// `_CPPORT` — matches the C layout (PUCHAR / ULONG / USHORT).
#[repr(C)]
pub struct CPPORT {
    pub Address: *mut u8,
    pub BaudRate: u32,
    pub Flags: u16,
}

// `UCHAR RingIndicator;` — file-global probe state in the C. Single-threaded
// boot/KD context; an atomic keeps it sound without `static mut`.
static RING_INDICATOR: AtomicU8 = AtomicU8::new(0);

fn fifo(uart: &mut Uart<'_>, enabled: bool) {
    uart.write(
        Write::FifoControl,
        if enabled {
            SERIAL_FCR_ENABLE | SERIAL_FCR_RCVR_RESET | SERIAL_FCR_TXMT_RESET
        } else {
            SERIAL_FCR_DISABLE
        },
    );
}

#[no_mangle]
pub unsafe extern "system" fn CpEnableFifo(Address: *mut u8, Enable: u8) {
    let _ = Uart::with(Address, |mut uart| fifo(&mut uart, Enable != 0));
}

fn set_baud(uart: &mut Uart<'_>, rate: u32) {
    let mode = CLOCK_RATE / rate;
    let lcr = uart.read(Read::LineControl);
    uart.write(Write::LineControl, lcr | SERIAL_LCR_DLAB);
    uart.write(Write::TransmitOrDivisorLow, mode as u8);
    uart.write(Write::InterruptOrDivisorHigh, (mode >> 8) as u8);
    uart.write(Write::LineControl, lcr);
}

#[no_mangle]
pub unsafe extern "system" fn CpSetBaud(Port: *mut CPPORT, BaudRate: u32) {
    if BaudRate != 0
        && Uart::with((*Port).Address, |mut uart| set_baud(&mut uart, BaudRate)).is_some()
    {
        (*Port).BaudRate = BaudRate;
    }
}

#[no_mangle]
pub unsafe extern "system" fn CpInitialize(
    Port: *mut CPPORT,
    Address: *mut u8,
    BaudRate: u32,
) -> i32 {
    if Port.is_null() || Address.is_null() || BaudRate == 0 {
        return STATUS_INVALID_PARAMETER;
    }
    Uart::with(Address, |mut uart| {
        if !(ComPortTest1(&mut uart) || ComPortTest2(&mut uart)) {
            return STATUS_NOT_FOUND;
        }
        (*Port).Address = Address;
        (*Port).BaudRate = 0;
        (*Port).Flags = 0;
        uart.write(Write::LineControl, 0);
        uart.write(Write::InterruptOrDivisorHigh, 0);
        uart.write(
            Write::ModemControl,
            SERIAL_MCR_DTR | SERIAL_MCR_RTS | SERIAL_MCR_OUT2,
        );
        set_baud(&mut uart, BaudRate);
        (*Port).BaudRate = BaudRate;
        uart.write(
            Write::LineControl,
            SERIAL_8_DATA | SERIAL_1_STOP | SERIAL_NONE_PARITY,
        );
        fifo(&mut uart, true);
        let _ = uart.read(Read::Receive);
        STATUS_SUCCESS
    })
    .unwrap_or(STATUS_INVALID_PARAMETER)
}

fn ComPortTest1(uart: &mut Uart<'_>) -> bool {
    // 16550/16450 loopback (diagnostic) probe — the MS Headless sequence.
    let mut ret = false;

    let mcr = uart.read(Read::ModemControl);

    // Enable loop (diagnostic) mode, clear all modem output bits.
    uart.write(Write::ModemControl, SERIAL_MCR_LOOP);
    uart.write(Write::ModemControl, SERIAL_MCR_LOOP);

    let msr = uart.read(Read::ModemStatus);
    if (msr & (SERIAL_MSR_CTS | SERIAL_MSR_DSR | SERIAL_MSR_RI | SERIAL_MSR_DCD)) == 0x00 {
        // Set OUT1 in loopback (Windows variant).
        uart.write(Write::ModemControl, SERIAL_MCR_OUT1 | SERIAL_MCR_LOOP);
        let msr = uart.read(Read::ModemStatus);
        if msr & SERIAL_MSR_RI != 0 {
            ret = true;
        }
    }

    // Restore the MCR.
    uart.write(Write::ModemControl, mcr);
    ret
}

fn ComPortTest2(uart: &mut Uart<'_>) -> bool {
    // Scratch-register availability probe; absent → no port.
    let mut byte: u8 = 0;
    loop {
        uart.write(Write::Scratch, byte);
        if uart.read(Read::Scratch) != byte {
            return false;
        }
        byte = byte.wrapping_add(1);
        if byte == 0 {
            break;
        }
    }
    true
}

#[no_mangle]
pub unsafe extern "system" fn CpDoesPortExist(Address: *mut u8) -> u8 {
    Uart::with(Address, |mut uart| {
        (ComPortTest1(&mut uart) || ComPortTest2(&mut uart)) as u8
    })
    .unwrap_or(0)
}

fn read_lsr(uart: &mut Uart<'_>, flags: &mut u16, ExpectedValue: u8) -> u8 {
    let lsr = uart.read(Read::LineStatus);
    if lsr & ExpectedValue == 0 {
        // Track ring-indicator toggles to detect modem-control mode.
        let msr = uart.read(Read::ModemStatus);
        let bit = if msr & SERIAL_MSR_RI != 0 { 1 } else { 2 };
        let ri = RING_INDICATOR.fetch_or(bit, Ordering::Relaxed) | bit;
        if ri == 3 {
            *flags |= CPPORT_FLAG_MODEM_CONTROL;
        }
    }
    lsr
}

#[no_mangle]
pub unsafe extern "system" fn CpReadLsr(Port: *mut CPPORT, ExpectedValue: u8) -> u8 {
    Uart::with((*Port).Address, |mut uart| {
        read_lsr(&mut uart, &mut (*Port).Flags, ExpectedValue)
    })
    .unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "system" fn CpGetByte(
    Port: *mut CPPORT,
    Byte: *mut u8,
    Wait: u8,
    Poll: u8,
) -> u16 {
    let port = &mut *Port;
    let mut limit: u32 = if Wait != 0 { TIMEOUT_COUNT } else { 1 };

    Uart::with(port.Address, |mut uart| {
        while limit != 0 {
            limit -= 1;
            let lsr = read_lsr(&mut uart, &mut port.Flags, SERIAL_LSR_DR);
            if (lsr & SERIAL_LSR_DR) == SERIAL_LSR_DR {
                // Error → clear the byte and fail.
                if lsr & (SERIAL_LSR_FE | SERIAL_LSR_PE | SERIAL_LSR_OE) != 0 {
                    *Byte = 0;
                    return CP_GET_ERROR;
                }
                // Poll-only: report data present without consuming.
                if Poll != 0 {
                    return CP_GET_SUCCESS;
                }
                *Byte = uart.read(Read::Receive);
                // CPPORT_FLAG_MODEM_CONTROL CD handling: not implemented (as in C).
                return CP_GET_SUCCESS;
            }
        }

        // No data — reset LSR tracking.
        read_lsr(&mut uart, &mut port.Flags, 0);
        CP_GET_NODATA
    })
    .unwrap_or(CP_GET_NODATA)
}

#[no_mangle]
pub unsafe extern "system" fn CpPutByte(Port: *mut CPPORT, Byte: u8) {
    let _ = Uart::with((*Port).Address, |mut uart| {
        while (read_lsr(&mut uart, &mut (*Port).Flags, SERIAL_LSR_THRE) & SERIAL_LSR_THRE) == 0 {}
        uart.write(Write::TransmitOrDivisorLow, Byte);
    });
}

// ── staticlib runtime stubs (mirror kdcom-rust / hal-rust) ─────────────────
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            core::arch::asm!("hlt");
        }
        #[cfg(target_arch = "aarch64")]
        unsafe {
            core::arch::asm!("wfe", options(nomem, nostack));
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64")))]
        core::hint::spin_loop();
    }
}

// `rust_eh_personality`, which `core` refers to.
extern crate eh_personality;
