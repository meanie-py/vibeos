//! Advanced Boot Options (F5/F8) menu for NT-family entries — upstream ntldr/advopts.c
//! (Hermès Bélusca-Maïto, 2012-2026). Upstream split this out of options.c: the F8 menu is
//! now an OS-specific `OsMenu` of the NT loading methods (bootmgr.rs), and the chosen
//! options are described per OS entry in `OperatingSystemItem::AdvBootOptsDesc`.
//!
//! The options themselves are applied by `AppendBootTimeOptions`, which now goes through
//! `NtLdrUpdateOptions`: a SAFEBOOT choice REPLACES any `/SAFEBOOT:` already in the entry's
//! options (they are self-excluding) and "Debugging Mode" removes `NODEBUG`, where the old
//! port only appended and left the kernel two contradicting switches.

use ntkrnl_sys::base::*;
use ntkrnl_sys::ddk::{PCSTR, PSTR};
use crate::frldr::*;
use crate::ntldropts::{NtLdrAddOptions, NtLdrUpdateOptions};
use crate::options::DisplayBootTimeOptions;
use crate::oslist::OperatingSystemItem;
use crate::bootmgr::EditOperatingSystemEntry;
use crate::custom::OptionMenuReboot;

extern "C" {
    fn UiDrawBackdrop(DrawHeight: ULONG);
    fn UiGetScreenHeight() -> ULONG;
}

// winldr.h `enum SAFEBOOT_MODE` — the boot options are mutually exclusive.
pub const NO_OPTION: u32 = 0;
pub const SAFEBOOT: u32 = 1;
pub const SAFEBOOT_NETWORK: u32 = 2;
pub const SAFEBOOT_ALTSHELL: u32 = 3;
pub const SAFEBOOT_DSREPAIR: u32 = 4;
pub const LKG_CONFIG: u32 = 5;

// winldr.h BootFlags bits.
pub const BOOT_LOGGING: u32 = 1 << 0;
pub const BOOT_VGA_MODE: u32 = 1 << 1;
pub const BOOT_DEBUGGING: u32 = 1 << 2;

// x86 *ONLY*, DBG builds: HAL/Kernel auto-detection override (winldr.h).
#[cfg(all(target_arch = "x86", debug_assertions))]
pub const BOOT_AUTODETECT: u8 = 0;
#[cfg(all(target_arch = "x86", debug_assertions))]
pub const BOOT_ACPI_APIC: u8 = 1;
#[cfg(all(target_arch = "x86", debug_assertions))]
pub const BOOT_ACPI_SMP: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Separator,
    SafeBoot,
    SafeBootNetwork,
    SafeBootAltShell,
    SafeBootDSRepair,
    BootLog,
    VGAMode,
    LKGConfig,
    DebugMode,
    #[cfg(all(target_arch = "x86", debug_assertions))]
    BootAcpiApic,
    #[cfg(all(target_arch = "x86", debug_assertions))]
    BootAcpiSmp,
    // options.h defines HAS_OPTION_MENU_EDIT_CMDLINE.
    EditBootCmdLine,
    StartNormally,
    Reboot,
    BackToPrevMenu,
}

struct AdvBootOption {
    id: Action,
    item: &'static [u8], // NUL-terminated, or empty for a separator
}

const fn opt(id: Action, item: &'static [u8]) -> AdvBootOption {
    AdvBootOption { id, item }
}

/// `AdvBootOptions[]`. The description indices used by `GetBootOptionsDescription` (0, 1,
/// 2, 4, 5, 6, 7, 8) are positions in THIS list and must stay in step with it, as in the C.
static ADV_BOOT_OPTIONS: &[AdvBootOption] = &[
    opt(Action::SafeBoot, b"Safe Mode\0"),
    opt(Action::SafeBootNetwork, b"Safe Mode with Networking\0"),
    opt(Action::SafeBootAltShell, b"Safe Mode with Command Prompt\0"),
    opt(Action::Separator, b""),
    opt(Action::BootLog, b"Enable Boot Logging\0"),
    opt(Action::VGAMode, b"Enable VGA Mode\0"),
    opt(Action::LKGConfig, b"Last Known Good Configuration\0"),
    opt(Action::SafeBootDSRepair, b"Directory Services Restore Mode\0"),
    opt(Action::DebugMode, b"Debugging Mode\0"),
    // For x86 *ONLY*, allow the user to override HAL/Kernel auto-detection. The C list puts
    // a NULL-item entry first (a separator in the menu); kept for an identical menu.
    #[cfg(all(target_arch = "x86", debug_assertions))]
    opt(Action::Separator, b""),
    #[cfg(all(target_arch = "x86", debug_assertions))]
    opt(Action::BootAcpiApic, b"Boot with ACPI APIC\0"),
    #[cfg(all(target_arch = "x86", debug_assertions))]
    opt(Action::BootAcpiSmp, b"Boot with ACPI Multiprocessor\0"),
    opt(Action::Separator, b""),
    opt(Action::EditBootCmdLine, b"Edit Boot Command Line (F10)\0"),
    opt(Action::StartNormally, b"Start ReactOS normally\0"),
    opt(Action::Reboot, b"Reboot\0"),
    opt(Action::BackToPrevMenu, b"Return to OS Choices menu\0"),
];
const MAX_ITEMS: usize = 24;

fn item(i: usize) -> PCSTR {
    ADV_BOOT_OPTIONS[i].item.as_ptr() as PCSTR
}

// Advanced NT boot options (global, as in the C: one choice applies to whichever entry boots).
pub static mut BootOptionChoice: u32 = NO_OPTION;
#[cfg(all(target_arch = "x86", debug_assertions))]
pub static mut HALAutoDetectMode: u8 = BOOT_AUTODETECT;
pub static mut BootFlags: u32 = 0;

unsafe fn cat(dst: PSTR, size: SIZE_T, s: PCSTR) {
    let _ = RtlStringCbCatA(dst, size, s);
}

unsafe fn cat_sep(dst: PSTR, size: SIZE_T, s: PCSTR) {
    if *dst != 0 {
        cat(dst, size, b", \0".as_ptr() as PCSTR);
    }
    cat(dst, size, s);
}

/// The human-readable description of the current choices, for the bottom of the screen.
unsafe fn GetBootOptionsDescription(BootOptsDesc: PSTR, BootOptsDescSize: SIZE_T) {
    // Keep in sync with SAFEBOOT_MODE and ADV_BOOT_OPTIONS above.
    let option_names: [Option<usize>; 6] = [None, Some(0), Some(1), Some(2), Some(7), Some(6)];

    if BootOptsDescSize < 1 {
        return;
    }
    *BootOptsDesc = 0;

    #[cfg(all(target_arch = "x86", debug_assertions))]
    if HALAutoDetectMode != BOOT_AUTODETECT && HALAutoDetectMode <= BOOT_ACPI_SMP {
        let names: [&[u8]; 3] = [b"\0", b"ACPI APIC\0", b"ACPI Multiprocessor\0"];
        cat(BootOptsDesc, BootOptsDescSize, names[HALAutoDetectMode as usize].as_ptr() as PCSTR);
    }

    if let Some(Some(i)) = option_names.get(BootOptionChoice as usize) {
        cat_sep(BootOptsDesc, BootOptsDescSize, item(*i));
    }

    // The safe modes come with boot logging by default: show just the safe-mode name.
    if BootFlags & BOOT_LOGGING != 0
        && !matches!(BootOptionChoice, SAFEBOOT | SAFEBOOT_NETWORK | SAFEBOOT_ALTSHELL)
    {
        cat_sep(BootOptsDesc, BootOptsDescSize, item(4));
    }
    if BootFlags & BOOT_VGA_MODE != 0 {
        cat_sep(BootOptsDesc, BootOptsDescSize, item(5));
    }
    if BootFlags & BOOT_DEBUGGING != 0 {
        cat_sep(BootOptsDesc, BootOptsDescSize, item(8));
    }
}

/// The NT loading methods' `OsMenu` (F5/F8), and what the old global F8 menu became.
#[no_mangle]
pub unsafe extern "C" fn MenuNTOptions(OperatingSystem: *mut OperatingSystemItem) {
    let mut actions = [Action::Separator; MAX_ITEMS];
    let mut list: [PCSTR; MAX_ITEMS] = [core::ptr::null(); MAX_ITEMS];
    let mut count = 0usize;
    let mut SelectedMenuItem: ULONG = 0;

    // Build the menu, filtering out what does not apply, defaulting to "Start normally".
    for o in ADV_BOOT_OPTIONS {
        if o.id == Action::BackToPrevMenu && OperatingSystem.is_null() {
            continue;
        }
        // The HAL override is for standard BIOS PCs only (not UEFI, Xbox, PC-98).
        #[cfg(all(target_arch = "x86", debug_assertions, feature = "uefi"))]
        if matches!(o.id, Action::BootAcpiApic | Action::BootAcpiSmp) {
            continue;
        }
        if o.id == Action::StartNormally {
            SelectedMenuItem = count as ULONG;
        }
        actions[count] = o.id;
        list[count] = if o.item.is_empty() { core::ptr::null() } else { o.item.as_ptr() as PCSTR };
        count += 1;
    }

    loop {
        // Redraw the backdrop, but don't overwrite the boot options line.
        UiDrawBackdrop(UiGetScreenHeight() - 2);
        if !OperatingSystem.is_null() {
            DisplayBootTimeOptions(OperatingSystem);
        }

        if UiDisplayMenu(
            b"Please select an option:\0".as_ptr() as PCSTR,
            core::ptr::null(),
            list.as_mut_ptr(),
            count as ULONG,
            SelectedMenuItem,
            -1,
            &mut SelectedMenuItem,
            1,
            None,
            core::ptr::null_mut(),
        ) == 0
        {
            return; // ESC
        }

        match actions[SelectedMenuItem as usize] {
            Action::SafeBoot => {
                BootOptionChoice = SAFEBOOT;
                BootFlags |= BOOT_LOGGING;
            }
            Action::SafeBootNetwork => {
                BootOptionChoice = SAFEBOOT_NETWORK;
                BootFlags |= BOOT_LOGGING;
            }
            Action::SafeBootAltShell => {
                BootOptionChoice = SAFEBOOT_ALTSHELL;
                BootFlags |= BOOT_LOGGING;
            }
            Action::BootLog => BootFlags |= BOOT_LOGGING,
            Action::VGAMode => BootFlags |= BOOT_VGA_MODE,
            Action::LKGConfig => BootOptionChoice = LKG_CONFIG,
            Action::SafeBootDSRepair => BootOptionChoice = SAFEBOOT_DSREPAIR,
            Action::DebugMode => BootFlags |= BOOT_DEBUGGING,
            #[cfg(all(target_arch = "x86", debug_assertions))]
            Action::BootAcpiApic => HALAutoDetectMode = BOOT_ACPI_APIC,
            #[cfg(all(target_arch = "x86", debug_assertions))]
            Action::BootAcpiSmp => HALAutoDetectMode = BOOT_ACPI_SMP,
            Action::EditBootCmdLine => {
                if !OperatingSystem.is_null() {
                    EditOperatingSystemEntry(OperatingSystem);
                }
                continue; // goto doMenu
            }
            Action::StartNormally => {
                // Reset all the parameters to their default values.
                BootOptionChoice = NO_OPTION;
                #[cfg(all(target_arch = "x86", debug_assertions))]
                {
                    HALAutoDetectMode = BOOT_AUTODETECT;
                }
                BootFlags = 0;
            }
            Action::Reboot => {
                OptionMenuReboot();
                return;
            }
            Action::BackToPrevMenu | Action::Separator => return,
        }
        break;
    }

    // Update the human-readable boot-option description.
    if !OperatingSystem.is_null() {
        let desc = &mut (*OperatingSystem).AdvBootOptsDesc;
        GetBootOptionsDescription(desc.as_mut_ptr(), desc.len());
    }
}

/// Apply the chosen boot-time options to an entry's NT load options, in place.
#[no_mangle]
pub unsafe extern "C" fn AppendBootTimeOptions(BootOptions: PSTR, BootOptionsSize: SIZE_T) {
    // Keep in sync with SAFEBOOT_MODE.
    let options_str: [&[u8]; 6] = [
        b"\0",
        b"SAFEBOOT:MINIMAL SOS NOGUIBOOT\0",
        b"SAFEBOOT:NETWORK SOS NOGUIBOOT\0",
        b"SAFEBOOT:MINIMAL(ALTERNATESHELL) SOS NOGUIBOOT\0",
        b"SAFEBOOT:DSREPAIR SOS\0",
        b"\0",
    ];
    if BootOptions.is_null() || BootOptionsSize < 1 {
        return;
    }
    let size = BootOptionsSize.min(ULONG::MAX as SIZE_T) as ULONG;
    let mut to_add: [PCSTR; 2] = [core::ptr::null(); 2];
    let mut to_remove: [PCSTR; 2] = [core::ptr::null(); 2];

    #[cfg(all(target_arch = "x86", debug_assertions))]
    if HALAutoDetectMode != BOOT_AUTODETECT && HALAutoDetectMode <= BOOT_ACPI_SMP {
        let auto: [&[u8]; 3] = [b"\0", b"HAL=halaacpi.dll\0", b"HAL=halmacpi.dll KERNEL=ntkrnlmp.exe\0"];
        let hal_remove: [PCSTR; 3] = [
            b"/HAL=/KERNEL=\0".as_ptr() as PCSTR,
            b"/DETECTHAL\0".as_ptr() as PCSTR,
            core::ptr::null(),
        ];
        to_add[0] = auto[HALAutoDetectMode as usize].as_ptr() as PCSTR;
        NtLdrUpdateOptions(BootOptions, size, 0, to_add.as_ptr(), hal_remove.as_ptr());
    }

    match BootOptionChoice {
        SAFEBOOT | SAFEBOOT_NETWORK | SAFEBOOT_ALTSHELL | SAFEBOOT_DSREPAIR => {
            // SAFEBOOT(:) options are self-excluding.
            to_add[0] = options_str[BootOptionChoice as usize].as_ptr() as PCSTR;
            to_remove[0] = b"/SAFEBOOT/SAFEBOOT:\0".as_ptr() as PCSTR;
            NtLdrUpdateOptions(BootOptions, size, 1, to_add.as_ptr(), to_remove.as_ptr());
        }
        LKG_CONFIG => {
            DbgPrint(b"Last known good configuration is not yet supported!\n\0".as_ptr() as PCSTR);
        }
        _ => {}
    }

    if BootFlags & BOOT_LOGGING != 0 {
        NtLdrAddOptions(BootOptions, size, 1, b"BOOTLOG\0".as_ptr() as PCSTR);
    }
    if BootFlags & BOOT_VGA_MODE != 0 {
        NtLdrAddOptions(BootOptions, size, 1, b"BASEVIDEO\0".as_ptr() as PCSTR);
    }
    if BootFlags & BOOT_DEBUGGING != 0 {
        // Remove NODEBUG if present, since we want debugging enabled.
        to_add[0] = b"DEBUG\0".as_ptr() as PCSTR;
        to_remove[0] = b"NODEBUG\0".as_ptr() as PCSTR;
        NtLdrUpdateOptions(BootOptions, size, 1, to_add.as_ptr(), to_remove.as_ptr());
    }
}
