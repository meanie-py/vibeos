//! x86-shared backends — hardware register pokes for PC-AT class
//! hardware: 8259 PIC, LAPIC/IOAPIC, 8237 ISA DMA, CMOS/RTC, PIT,
//! port-I/O PCI config, real-mode BIOS thunks, etc.
//!
//! Compiled for both i386 and amd64 targets.

// FreeLDR `--features minihal` keep-set mirrors the C
// hal/halx86/minihal/CMakeLists.txt MINI_HAL_SOURCE list (beep, bushndlr,
// bussupp, clock, cmos, cmosbus, drive, isabus, misc, nmi, pcibus,
// reboot, spinlock, timer, usage) + loader essentials (minihal_stubs ←
// halinit, pic_pic ← pic minihal stubs, irql, portio, buildtype, up,
// pcr, dma per-item-gated). Every other module is full-HAL and is
// `#[cfg(not(feature = "minihal"))]` so its kernel deps stay out of
// libhal_rust_mini.a. feedback_freeldr_clean_build_regression
// APIC interrupt-model backend (LAPIC/IOAPIC/TPR). The two interrupt flavors are
// written as cfg expressions throughout this crate (a build script used to emit
// them as `hal_apic`/`hal_pic`, which kept hal-rust out of the artifact store):
//   APIC: any(target_arch = "x86_64", all(target_arch = "x86", feature = "apic"))
//   PIC:  all(target_arch = "x86", not(feature = "apic"))
// amd64 is always APIC; i386 is APIC with the `apic` feature (i386-apic-hal lane).
#[cfg(any(target_arch = "x86_64", all(target_arch = "x86", feature = "apic")))]
pub mod apic;
#[cfg(any(target_arch = "x86_64", all(target_arch = "x86", feature = "apic")))]
pub mod apic_halinit;
#[cfg(any(target_arch = "x86_64", all(target_arch = "x86", feature = "apic")))]
pub mod apictimer;
pub mod beep;
pub mod buildtype;
#[cfg(target_arch = "x86_64")]
pub mod busemul;
pub mod clock;
pub mod cmos;
pub mod cmosbus;
#[cfg(not(feature = "minihal"))]
pub mod display;
pub mod dma;
pub mod drive;
#[cfg(all(target_arch = "x86_64", not(feature = "minihal")))]
pub mod x2apic;
// halacpi: ACPI HAL identity + table walker. Was x86_64-only; un-gated to
// x86 too for the i386 ACPI-HAL backport (task #4 — gives i386 ACPI\PNP0303
// PS/2 enumeration). Keeps PIC interrupt delivery (pic*/timer/portio stay).
#[cfg(not(feature = "minihal"))]
pub mod halacpi;
#[cfg(not(feature = "minihal"))]
pub mod halinit;
#[cfg(not(feature = "minihal"))]
pub mod halpnpdd;
pub mod irql;
pub mod isabus;
#[cfg(not(feature = "minihal"))]
pub mod kdpci;
#[cfg(any(target_arch = "x86_64", all(target_arch = "x86", feature = "apic")))]
pub mod madt;
#[cfg(not(feature = "minihal"))]
pub mod memory;
pub mod misc;
pub mod nmi;
pub mod pcibus;
pub mod pcr;
pub mod pic;
#[cfg(not(feature = "minihal"))]
pub mod processor;
pub mod reboot;
#[cfg(any(target_arch = "x86_64", all(target_arch = "x86", feature = "apic")))]
mod interrupt;
#[cfg(any(target_arch = "x86_64", all(target_arch = "x86", feature = "apic")))]
pub mod rtctimer;
pub mod spinlock;
#[cfg(not(feature = "minihal"))]
pub mod sysbus;
#[cfg(not(feature = "minihal"))]
pub mod sysinfo;
#[cfg(any(target_arch = "x86_64", all(target_arch = "x86", feature = "apic")))]
pub mod tsc;
// SMP AP-start + real-IPI backend (smp-bringup-quest.md M2/M5). Keyed on the
// APIC flavor, not the arch: amd64 is always hal_apic, and i386 gets it on the
// (now default) APIC HAL — SMP requires the LAPIC/IOAPIC/MADT the PIC flavor
// lacks, so hal_pic stays UP. The colliding UP stubs in up.rs/processor.rs are
// cfg'd out under this same condition (their stub gate flips to hal_pic).
#[cfg(all(feature = "smp", any(target_arch = "x86_64", all(target_arch = "x86", feature = "apic")), not(feature = "minihal")))]
pub mod smp_processor;
#[cfg(all(feature = "smp", any(target_arch = "x86_64", all(target_arch = "x86", feature = "apic")), not(feature = "minihal")))]
pub(crate) mod trampoline;
pub mod up;
pub mod usage;
// x86bios / bios (INT10 + V86 real-mode BIOS emulation via fast486) removed:
// pre-Vista platform support, dead under UEFI. The only consumer (videoprt
// INT10) was stubbed and the legacy video miniports were dropped.
