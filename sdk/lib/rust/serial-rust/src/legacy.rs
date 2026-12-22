use crate::types::*;
use crate::glue::*;
use ntkrnl_sys::base::*;

// Share Cport's byte-wide NS16550 definitions and x86 port instructions.
// The ARM64 serial driver has no mapped UART. Its hardware stubs always
// fail the LCR probe, so it must never select Cport's MMIO backend.
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[path = "../../cport-rust/src/uart.rs"]
pub(crate) mod uart;

/// # Safety
/// The caller owns the assigned eight-port window during detection.
/// Run before connecting the ISR or allowing any other programming.
#[no_mangle]
pub unsafe extern "C" fn SerialDetectUartType(BaseAddress: PUCHAR) -> UART_TYPE {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        uart::Uart::with(BaseAddress, detect).unwrap_or(UartUnknown)
    }
    #[cfg(target_arch = "aarch64")]
    {
        let _ = BaseAddress;
        UartUnknown
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn detect(mut port: uart::Uart<'_>) -> UART_TYPE {
    use uart::{Read, Write};

    let lcr = port.read(Read::LineControl);
    port.write(Write::LineControl, !lcr);
    let test = !port.read(Read::LineControl);
    port.write(Write::LineControl, lcr);
    if test != lcr {
        return UartUnknown;
    }

    // Register reads have side effects. Keep the original order, including
    // the two consecutive scratch reads before the first test write.
    port.read(Read::Receive);
    port.read(Read::InterruptEnableOrDivisorHigh);
    port.read(Read::InterruptIdentification);
    port.read(Read::LineControl);
    port.read(Read::ModemControl);
    port.read(Read::LineStatus);
    port.read(Read::ModemStatus);
    port.read(Read::Scratch);

    let saved = port.read(Read::Scratch);
    port.write(Write::Scratch, 0x5a);
    let first = port.read(Read::Scratch);
    port.write(Write::Scratch, 0xa5);
    let second = port.read(Read::Scratch);
    port.write(Write::Scratch, saved);
    if first != 0x5a || second != 0xa5 {
        return Uart8250;
    }

    let enabled = port.read(Read::InterruptIdentification) & 0x80 != 0;
    port.write(Write::FifoControl, SR_FCR_ENABLE_FIFO as UCHAR);
    let status = port.read(Read::InterruptIdentification) & 0xc0;
    if !enabled {
        port.write(Write::FifoControl, 0);
    }
    match status {
        0 => Uart16450,
        0x40 | 0x80 => Uart16550,
        _ => Uart16550A,
    }
}

// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * COPYRIGHT:       See COPYING in the top level directory
//  * PROJECT:         Serial port driver
//  * FILE:            drivers/bus/serial/legacy.c
//  * PURPOSE:         Legacy serial port enumeration
//  *
//  * PROGRAMMERS:     Herv� Poussineau (hpoussin@reactos.org)
//  *                  Mark Junker (mjscod@gmx.de)
//  */
//
// #include "serial.h"
//
// #include <debug.h>
//
// UART_TYPE
// SerialDetectUartType(
// 	IN PUCHAR BaseAddress)
// {
// 	UCHAR Lcr, TestLcr;
// 	UCHAR OldScr, Scr5A, ScrA5;
// 	BOOLEAN FifoEnabled;
// 	UCHAR NewFifoStatus;
//
// 	Lcr = READ_PORT_UCHAR(SER_LCR(BaseAddress));
// 	WRITE_PORT_UCHAR(SER_LCR(BaseAddress), Lcr ^ 0xFF);
// 	TestLcr = READ_PORT_UCHAR(SER_LCR(BaseAddress)) ^ 0xFF;
// 	WRITE_PORT_UCHAR(SER_LCR(BaseAddress), Lcr);
//
// 	/* Accessing the LCR must work for a usable serial port */
// 	if (TestLcr != Lcr)
// 		return UartUnknown;
//
// 	/* Ensure that all following accesses are done as required */
// 	READ_PORT_UCHAR(SER_RBR(BaseAddress));
// 	READ_PORT_UCHAR(SER_IER(BaseAddress));
// 	READ_PORT_UCHAR(SER_IIR(BaseAddress));
// 	READ_PORT_UCHAR(SER_LCR(BaseAddress));
// 	READ_PORT_UCHAR(SER_MCR(BaseAddress));
// 	READ_PORT_UCHAR(SER_LSR(BaseAddress));
// 	READ_PORT_UCHAR(SER_MSR(BaseAddress));
// 	READ_PORT_UCHAR(SER_SCR(BaseAddress));
//
// 	/* Test scratch pad */
// 	OldScr = READ_PORT_UCHAR(SER_SCR(BaseAddress));
// 	WRITE_PORT_UCHAR(SER_SCR(BaseAddress), 0x5A);
// 	Scr5A = READ_PORT_UCHAR(SER_SCR(BaseAddress));
// 	WRITE_PORT_UCHAR(SER_SCR(BaseAddress), 0xA5);
// 	ScrA5 = READ_PORT_UCHAR(SER_SCR(BaseAddress));
// 	WRITE_PORT_UCHAR(SER_SCR(BaseAddress), OldScr);
//
// 	/* When non-functional, we have a 8250 */
// 	if (Scr5A != 0x5A || ScrA5 != 0xA5)
// 		return Uart8250;
//
// 	/* Test FIFO type */
// 	FifoEnabled = (READ_PORT_UCHAR(SER_IIR(BaseAddress)) & 0x80) != 0;
// 	WRITE_PORT_UCHAR(SER_FCR(BaseAddress), SR_FCR_ENABLE_FIFO);
// 	NewFifoStatus = READ_PORT_UCHAR(SER_IIR(BaseAddress)) & 0xC0;
// 	if (!FifoEnabled)
// 		WRITE_PORT_UCHAR(SER_FCR(BaseAddress), 0);
// 	switch (NewFifoStatus)
// 	{
// 		case 0x00:
// 			return Uart16450;
// 		case 0x40:
// 		case 0x80:
// 			/* Not sure about this but the documentation says that 0x40
// 			 * indicates an unusable FIFO but my tests only worked
// 			 * with 0x80 */
// 			return Uart16550;
// 	}
//
// 	/* FIFO is only functional for 16550A+ */
// 	return Uart16550A;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
