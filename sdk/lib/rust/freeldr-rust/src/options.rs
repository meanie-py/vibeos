use ntkrnl_sys::base::*;
use crate::frldr::*;
use ntkrnl_sys::ddk::{PCSTR};
use core::ffi::c_void;
use crate::oslist::OperatingSystemItem;
use crate::bootmgr::EditOperatingSystemEntry;
use crate::custom::{OptionMenuCustomBoot, OptionMenuReboot};

extern "C" {
    // ui.rs / noui.rs co-located fns — declared `pub extern "C"`.
    fn UiDrawBackdrop(DrawHeight: ULONG);
    fn UiEditBox(MessageText: PCSTR, EditTextBuffer: PCHAR, Length: ULONG) -> BOOLEAN;
    fn UiGetScreenHeight() -> ULONG;
    fn UiGetMenuBgColor() -> UCHAR;
    // PCHAR, not PCSTR: the C splits this buffer in place with NULs.
    fn DbgParseDebugChannels(Channels: PCHAR);
}

// ATTR(fg,bg) is the (UCHAR)(((bg)<<4)|((fg)&0xF)) macro from ui.h. Translate
// to a const fn for typecheck purity.
#[inline(always)]
const fn ATTR(fg: UCHAR, bg: UCHAR) -> UCHAR {
    (bg << 4) | (fg & 0xF)
}

// ---- file-scope preamble (translated) ----
// Raw `*const i8` is !Sync; wrap so each pub static can sit in static storage.
#[repr(transparent)]
pub struct PcstrSync(pub PCSTR);
unsafe impl Sync for PcstrSync {}
#[repr(transparent)]
pub struct PcstrArraySync<const N: usize>(pub [PCSTR; N]);
unsafe impl<const N: usize> Sync for PcstrArraySync<N> {}

pub static FrldrDbgMsg: PcstrSync = PcstrSync(b"Enable FreeLdr debug channels\nAcceptable syntax: [level1]#channel1[,[level2]#channel2]\nlevel can be one of: trace,warn,fixme,err\n  if the level is omitted all levels\n  are enabled for the specified channel\n# can be either + or -\nchannel can be one of the following:\n  all,warning,memory,filesystem,inifile,ui,disk,cache,registry,\n  reactos,linux,hwdetect,windows,peloader,scsiport,heap\nExamples:\n  trace+windows,trace+reactos\n  +hwdetect,err-disk\n  +peloader\nNOTE: all letters must be lowercase, no spaces allowed.\0".as_ptr() as PCSTR);

// Named menu IDs (options.c FRLDR_SETUP_ACTION). options.h defines both
// HAS_OPTION_MENU_EDIT_CMDLINE and HAS_OPTION_MENU_CUSTOM_BOOT.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Separator,
    Debugging,
    EditBootCmdLine,
    CustomBoot,
    Reboot,
    BackToPrevMenu,
}

static FRLDR_OPTIONS: [(Action, &[u8]); 6] = [
    (Action::Debugging, b"FreeLdr debugging\0"),
    (Action::Separator, b""),
    (Action::EditBootCmdLine, b"Edit Boot Command Line (F10)\0"),
    (Action::CustomBoot, b"Custom Boot\0"),
    (Action::Reboot, b"Reboot\0"),
    (Action::BackToPrevMenu, b"Return to OS Choices menu\0"),
];

/// options.c FreeLdrSetupMenu: the F2 "Setup and Configuration" menu, and the fallback when
/// there is no usable freeldr.ini (`OperatingSystem` null: no "Return to OS Choices", no
/// command-line edit, and ESC reboots). The advanced boot options it used to share a menu
/// with are the NT entries' own F5/F8 menu now (advopts.rs).
#[no_mangle]
pub unsafe extern "C" fn FreeLdrSetupMenu(OperatingSystem: *mut OperatingSystemItem) {
    let mut actions = [Action::Separator; FRLDR_OPTIONS.len()];
    let mut list: [PCSTR; FRLDR_OPTIONS.len()] = [core::ptr::null(); FRLDR_OPTIONS.len()];
    let mut count = 0usize;
    let mut SelectedMenuItem: ULONG = 0;

    for (id, item) in FRLDR_OPTIONS.iter() {
        if matches!(id, Action::BackToPrevMenu | Action::EditBootCmdLine) && OperatingSystem.is_null() {
            continue;
        }
        actions[count] = *id;
        list[count] = if item.is_empty() { core::ptr::null() } else { item.as_ptr() as PCSTR };
        count += 1;
    }

    loop {
        UiDrawBackdrop(UiGetScreenHeight());
        if UiDisplayMenu(
            FREELDR_SETUP_TITLE.as_ptr() as PCSTR,
            if OperatingSystem.is_null() { b"Press ESC to reboot.\0".as_ptr() as PCSTR } else { core::ptr::null() },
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
            Action::Debugging => {
                let mut DebugChannelString: [CHAR; 100] = [0; 100];
                if UiEditBox(FrldrDbgMsg.0, DebugChannelString.as_mut_ptr(), DebugChannelString.len() as ULONG) != 0 {
                    DbgParseDebugChannels(DebugChannelString.as_mut_ptr());
                }
            }
            Action::EditBootCmdLine => {
                if !OperatingSystem.is_null() {
                    EditOperatingSystemEntry(OperatingSystem);
                }
            }
            Action::CustomBoot => OptionMenuCustomBoot(),
            Action::Reboot => {
                OptionMenuReboot();
                return;
            }
            Action::BackToPrevMenu | Action::Separator => return,
        }
    }
}

/// ver.h `VERSION " Setup and Configuration"` (VERSION = "FreeLoader v3.2").
const FREELDR_SETUP_TITLE: &[u8] = b"FreeLoader v3.2 Setup and Configuration\0";

/// Show an entry's chosen boot options at the bottom of the screen (upstream made this
/// per-OS: each entry keeps its own description, advopts.rs).
#[no_mangle]
pub unsafe extern "C" fn DisplayBootTimeOptions(OperatingSystem: *mut OperatingSystemItem) {
    const COLOR_LIGHTBLUE: UCHAR = 9;
    if OperatingSystem.is_null() || (*OperatingSystem).AdvBootOptsDesc[0] == 0 {
        return;
    }
    UiDrawText(
        0,
        UiGetScreenHeight() - 2,
        (*OperatingSystem).AdvBootOptsDesc.as_ptr(),
        ATTR(COLOR_LIGHTBLUE, UiGetMenuBgColor()),
    );
}

// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  *  FreeLoader
//  *  Copyright (C) 1998-2003  Brian Palmer  <brianp@sginet.com>
//  *
//  *  This program is free software; you can redistribute it and/or modify
//  *  it under the terms of the GNU General Public License as published by
//  *  the Free Software Foundation; either version 2 of the License, or
//  *  (at your option) any later version.
//  *
//  *  This program is distributed in the hope that it will be useful,
//  *  but WITHOUT ANY WARRANTY; without even the implied warranty of
//  *  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//  *  GNU General Public License for more details.
//  *
//  *  You should have received a copy of the GNU General Public License along
//  *  with this program; if not, write to the Free Software Foundation, Inc.,
//  *  51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA.
//  */
//
// /* INCLUDES *******************************************************************/
//
// #include <freeldr.h>
// #include <debug.h>
//
// /* GLOBALS ********************************************************************/
//
// PCSTR OptionsMenuList[] =
// {
//     "Safe Mode",
//     "Safe Mode with Networking",
//     "Safe Mode with Command Prompt",
//
//     NULL,
//
//     "Enable Boot Logging",
//     "Enable VGA Mode",
//     "Last Known Good Configuration",
//     "Directory Services Restore Mode",
//     "Debugging Mode",
//     "FreeLdr debugging",
//
//     NULL,
//
//     "Start ReactOS normally",
// #ifdef HAS_OPTION_MENU_EDIT_CMDLINE
//     "Edit Boot Command Line (F10)",
// #endif
// #ifdef HAS_OPTION_MENU_CUSTOM_BOOT
//     "Custom Boot",
// #endif
// #ifdef HAS_OPTION_MENU_REBOOT
//     "Reboot",
// #endif
// };
//
// const
// PCSTR FrldrDbgMsg = "Enable FreeLdr debug channels\n"
//                     "Acceptable syntax: [level1]#channel1[,[level2]#channel2]\n"
//                     "level can be one of: trace,warn,fixme,err\n"
//                     "  if the level is omitted all levels\n"
//                     "  are enabled for the specified channel\n"
//                     "# can be either + or -\n"
//                     "channel can be one of the following:\n"
//                     "  all,warning,memory,filesystem,inifile,ui,disk,cache,registry,\n"
//                     "  reactos,linux,hwdetect,windows,peloader,scsiport,heap\n"
//                     "Examples:\n"
//                     "  trace+windows,trace+reactos\n"
//                     "  +hwdetect,err-disk\n"
//                     "  +peloader\n"
//                     "NOTE: all letters must be lowercase, no spaces allowed.";
//
// /* The boot options are mutually exclusive */
// enum BootOption
// {
//     NO_OPTION = 0,
//
//     SAFE_MODE,
//     SAFE_MODE_WITH_NETWORKING,
//     SAFE_MODE_WITH_COMMAND_PROMPT,
//
//     LAST_KNOWN_GOOD_CONFIGURATION,
//     DIRECTORY_SERVICES_RESTORE_MODE,
// };
//
// static enum BootOption BootOptionChoice = NO_OPTION;
// static BOOLEAN BootLogging = FALSE;
// static BOOLEAN VgaMode = FALSE;
// static BOOLEAN DebuggingMode = FALSE;
//
// /* FUNCTIONS ******************************************************************/
//
// VOID DoOptionsMenu(IN OperatingSystemItem* OperatingSystem)
// {
//     ULONG SelectedMenuItem;
//     CHAR  DebugChannelString[100];
//
//     if (!UiDisplayMenu("Select an option:", NULL,
//                        OptionsMenuList,
//                        sizeof(OptionsMenuList) / sizeof(OptionsMenuList.0[0]),
//                        11, // Use "Start ReactOS normally" as default; see the switch below.
//                        -1,
//                        &SelectedMenuItem,
//                        TRUE,
//                        NULL, NULL))
//     {
//         /* The user pressed ESC */
//         return;
//     }
//
//     /* Clear the backdrop */
//     UiDrawBackdrop(UiGetScreenHeight());
//
//     switch (SelectedMenuItem)
//     {
//         case 0: // Safe Mode
//             BootOptionChoice = SAFE_MODE;
//             BootLogging = TRUE;
//             break;
//         case 1: // Safe Mode with Networking
//             BootOptionChoice = SAFE_MODE_WITH_NETWORKING;
//             BootLogging = TRUE;
//             break;
//         case 2: // Safe Mode with Command Prompt
//             BootOptionChoice = SAFE_MODE_WITH_COMMAND_PROMPT;
//             BootLogging = TRUE;
//             break;
//         // case 3: // Separator
//         //     break;
//         case 4: // Enable Boot Logging
//             BootLogging = TRUE;
//             break;
//         case 5: // Enable VGA Mode
//             VgaMode = TRUE;
//             break;
//         case 6: // Last Known Good Configuration
//             BootOptionChoice = LAST_KNOWN_GOOD_CONFIGURATION;
//             break;
//         case 7: // Directory Services Restore Mode
//             BootOptionChoice = DIRECTORY_SERVICES_RESTORE_MODE;
//             break;
//         case 8: // Debugging Mode
//             DebuggingMode = TRUE;
//             break;
//         case 9: // FreeLdr debugging
//             DebugChannelString[0] = 0;
//             if (UiEditBox(FrldrDbgMsg,
//                           DebugChannelString,
//                           sizeof(DebugChannelString) / sizeof(DebugChannelString[0])))
//             {
//                 DbgParseDebugChannels(DebugChannelString);
//             }
//             break;
//         // case 10: // Separator
//         //     break;
//         case 11: // Start ReactOS normally
//             // Reset all the parameters to their default values.
//             BootOptionChoice = NO_OPTION;
//             BootLogging = FALSE;
//             VgaMode = FALSE;
//             DebuggingMode = FALSE;
//             break;
// #ifdef HAS_OPTION_MENU_EDIT_CMDLINE
//         case 12: // Edit command line
//             EditOperatingSystemEntry(OperatingSystem);
//             break;
// #endif
// #ifdef HAS_OPTION_MENU_CUSTOM_BOOT
//         case 13: // Custom Boot
//             OptionMenuCustomBoot();
//             break;
// #endif
// #ifdef HAS_OPTION_MENU_REBOOT
//         case 14: // Reboot
//             OptionMenuReboot();
//             break;
// #endif
//     }
// }
//
// VOID DisplayBootTimeOptions(VOID)
// {
//     CHAR BootOptions[260];
//
//     switch (BootOptionChoice)
//     {
//         case SAFE_MODE:
//             strcpy(BootOptions, OptionsMenuList.0[0]);
//             break;
//
//         case SAFE_MODE_WITH_NETWORKING:
//             strcpy(BootOptions, OptionsMenuList.0[1]);
//             break;
//
//         case SAFE_MODE_WITH_COMMAND_PROMPT:
//             strcpy(BootOptions, OptionsMenuList.0[2]);
//             break;
//
//         case LAST_KNOWN_GOOD_CONFIGURATION:
//             strcpy(BootOptions, OptionsMenuList.0[6]);
//             break;
//
//         case DIRECTORY_SERVICES_RESTORE_MODE:
//             strcpy(BootOptions, OptionsMenuList.0[7]);
//             break;
//
//         default:
//             BootOptions[0] = ANSI_NULL;
//             break;
//     }
//
//     if (BootLogging)
//     {
//         if ( (BootOptionChoice != SAFE_MODE) &&
//              (BootOptionChoice != SAFE_MODE_WITH_NETWORKING) &&
//              (BootOptionChoice != SAFE_MODE_WITH_COMMAND_PROMPT) )
//         {
//             if (BootOptions[0] != ANSI_NULL)
//                 strcat(BootOptions, ", ");
//             strcat(BootOptions, OptionsMenuList.0[4]);
//         }
//     }
//
//     if (VgaMode)
//     {
//         if (BootOptions[0] != ANSI_NULL)
//             strcat(BootOptions, ", ");
//         strcat(BootOptions, OptionsMenuList.0[5]);
//     }
//
//     if (DebuggingMode)
//     {
//         if (BootOptions[0] != ANSI_NULL)
//             strcat(BootOptions, ", ");
//         strcat(BootOptions, OptionsMenuList.0[8]);
//     }
//
//     /* Display the chosen boot options */
//     UiDrawText(0,
//                UiGetScreenHeight() - 2,
//                BootOptions,
//                ATTR(COLOR_LIGHTBLUE, UiGetMenuBgColor()));
// }
//
// VOID AppendBootTimeOptions(PCHAR BootOptions)
// {
//     switch (BootOptionChoice)
//     {
//         case SAFE_MODE:
//             strcat(BootOptions, " /SAFEBOOT:MINIMAL /SOS /NOGUIBOOT");
//             break;
//
//         case SAFE_MODE_WITH_NETWORKING:
//             strcat(BootOptions, " /SAFEBOOT:NETWORK /SOS /NOGUIBOOT");
//             break;
//
//         case SAFE_MODE_WITH_COMMAND_PROMPT:
//             strcat(BootOptions, " /SAFEBOOT:MINIMAL(ALTERNATESHELL) /SOS /NOGUIBOOT");
//             break;
//
//         case LAST_KNOWN_GOOD_CONFIGURATION:
//             DbgPrint("Last known good configuration is not supported yet!\n");
//             break;
//
//         case DIRECTORY_SERVICES_RESTORE_MODE:
//             strcat(BootOptions, " /SAFEBOOT:DSREPAIR /SOS");
//             break;
//
//         default:
//             break;
//     }
//
//     if (BootLogging)
//         strcat(BootOptions, " /BOOTLOG");
//
//     if (VgaMode)
//         strcat(BootOptions, " /BASEVIDEO");
//
//     if (DebuggingMode)
//         strcat(BootOptions, " /DEBUG");
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
