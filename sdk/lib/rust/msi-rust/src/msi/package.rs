use crate::msi::dialog::ACTION_DialogBox;
use crate::msi::msiquery::MSI_DatabaseOpenViewW;
use crate::msi::format::MSI_FormatRecordW;
use crate::msi::database::MSI_OpenDatabaseW;
use crate::msi::msiquery::MSI_ViewClose;
use crate::msi::msiquery::MSI_ViewExecute;
use crate::msi::msiquery::MSI_ViewFetch;
use crate::msi::handle::MsiCloseHandle;
use crate::msi::install::MsiDoActionW;
use crate::msi::msi::MsiEnumComponentCostsW;
use crate::msi::format::MsiFormatRecordW;
use crate::msi::install::MsiGetComponentStateW;
use crate::msi::install::MsiGetFeatureCostW;
use crate::msi::install::MsiGetFeatureStateW;
use crate::msi::install::MsiGetLanguage;
use crate::msi::install::MsiGetMode;
use crate::msi::install::MsiGetSourcePathW;
use crate::msi::install::MsiGetTargetPathW;
use crate::msi::msi::MsiQueryProductStateW;
use crate::msi::install::MsiSequenceW;
use crate::msi::install::MsiSetComponentStateW;
use crate::msi::install::MsiSetFeatureStateW;
use crate::msi::install::MsiSetInstallLevel;
use crate::msi::install::MsiSetMode;
use crate::msi::install::MsiSetTargetPathW;
use crate::msi::handle::alloc_msi_remote_handle;
use crate::msi::handle::alloc_msihandle;
use crate::msi::handle::alloc_msiobject;
use crate::msi::format::deformat_string;
use crate::msi::dialog::msi_dialog_destroy;
use crate::msi::dialog::msi_event_cleanup_all_subscriptions;
use crate::msi::dialog::msi_event_fire;
use crate::msi::handle::msi_get_remote;
use crate::msi::action::msi_is_global_assembly;
use crate::msi::msi::msi_locate_product;
use crate::msi::action::msi_parse_command_line;
use crate::msi::action::msi_set_context;
use crate::msi::install::msi_strncpyW;
use crate::msi::install::msi_strncpyWtoA;
use crate::msi::handle::msihandle2msiinfo;
use crate::msi::handle::msiobj_addref;
use crate::msi::handle::msiobj_release;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_02478FC961A4: [u16; 19] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_04152469CE43: [u16; 9] = [0x0044u16, 0x0041, 0x0054, 0x0041, 0x0042, 0x0041, 0x0053, 0x0045, 0x0000];
pub static RUSTCONV_WSTR_0758A1C76ED5: [u16; 12] = [
    0x0053u16, 0x0065, 0x0074, 0x0050, 0x0072, 0x006F, 0x0067, 0x0072, 0x0065, 0x0073,
    0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_09B881C45A80: [u16; 17] = [
    0x004Du16, 0x0079, 0x0050, 0x0069, 0x0063, 0x0074, 0x0075, 0x0072, 0x0065, 0x0073,
    0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_0A237A9E995A: [u16; 14] = [
    0x004Eu16, 0x0065, 0x0074, 0x0048, 0x006F, 0x006F, 0x0064, 0x0046, 0x006F, 0x006C,
    0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_0C01F6FC300A: [u16; 9] = [0x0055u16, 0x0053, 0x0045, 0x0052, 0x004E, 0x0041, 0x004D, 0x0045, 0x0000];
pub static RUSTCONV_WSTR_0F71C3DFF786: [u16; 9] = [0x004Du16, 0x0073, 0x0069, 0x0041, 0x004D, 0x0044, 0x0036, 0x0034, 0x0000];
pub static RUSTCONV_WSTR_1115485D2694: [u16; 15] = [
    0x0054u16, 0x0065, 0x006D, 0x0070, 0x006C, 0x0061, 0x0074, 0x0065, 0x0046, 0x006F,
    0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_111D03C7241C: [u16; 6] = [0x0041u16, 0x0072, 0x006D, 0x0036, 0x0034, 0x0000];
pub static RUSTCONV_WSTR_1275BCADD056: [u16; 8] = [0x0053u16, 0x0063, 0x0072, 0x0065, 0x0065, 0x006E, 0x0058, 0x0000];
pub static RUSTCONV_WSTR_141851820EA9: [u16; 6] = [0x0025u16, 0x0075, 0x002E, 0x0025, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_1645A6D77C8B: [u16; 10] = [0x0053u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0044, 0x0069, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_180EAB7E65FC: [u16; 17] = [
    0x004Du16, 0x0073, 0x0069, 0x004E, 0x0054, 0x0050, 0x0072, 0x006F, 0x0064, 0x0075,
    0x0063, 0x0074, 0x0054, 0x0079, 0x0070, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_1869A9E97FFE: [u16; 22] = [
    0x0050u16, 0x0072, 0x006F, 0x0064, 0x0075, 0x0063, 0x0074, 0x0054, 0x006F, 0x0042,
    0x0065, 0x0052, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072, 0x0065,
    0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_1A1DAE0EED51: [u16; 3] = [0x0025u16, 0x0078, 0x0000];
pub static RUSTCONV_WSTR_1AA03B0B214A: [u16; 5] = [0x002Eu16, 0x006D, 0x0073, 0x0069, 0x0000];
pub static RUSTCONV_WSTR_1C43BDCFB361: [u16; 9] = [0x0041u16, 0x004C, 0x004C, 0x0055, 0x0053, 0x0045, 0x0052, 0x0053, 0x0000];
pub static RUSTCONV_WSTR_1E11A117FA32: [u16; 11] = [
    0x0041u16, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0044, 0x0061, 0x0074, 0x0061,
    0x0000,
];
pub static RUSTCONV_WSTR_1E28339E1FEB: [u16; 15] = [
    0x0050u16, 0x0065, 0x0072, 0x0073, 0x006F, 0x006E, 0x0061, 0x006C, 0x0046, 0x006F,
    0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_1F1BEB682E3B: [u16; 11] = [
    0x0056u16, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x004D, 0x0073, 0x0069,
    0x0000,
];
pub static RUSTCONV_WSTR_2430BA3418DD: [u16; 13] = [
    0x0053u16, 0x0065, 0x006E, 0x0064, 0x0054, 0x006F, 0x0046, 0x006F, 0x006C, 0x0064,
    0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_243D27BD4597: [u16; 6] = [0x0049u16, 0x006E, 0x0074, 0x0065, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_25EDECFBD9D5: [u16; 8] = [0x0055u16, 0x0049, 0x004C, 0x0065, 0x0076, 0x0065, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_2A05774F4BA0: [u16; 23] = [
    0x0052u16, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072, 0x0065, 0x0064,
    0x004F, 0x0072, 0x0067, 0x0061, 0x006E, 0x0069, 0x007A, 0x0061, 0x0074, 0x0069,
    0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_2E451B5C26AC: [u16; 15] = [
    0x0055u16, 0x0073, 0x0065, 0x0072, 0x004C, 0x0061, 0x006E, 0x0067, 0x0075, 0x0061,
    0x0067, 0x0065, 0x0049, 0x0044, 0x0000,
];
pub static RUSTCONV_WSTR_2EB06BCFC0DD: [u16; 22] = [
    0x004Du16, 0x0073, 0x0069, 0x004E, 0x0065, 0x0074, 0x0041, 0x0073, 0x0073, 0x0065,
    0x006D, 0x0062, 0x006C, 0x0079, 0x0053, 0x0075, 0x0070, 0x0070, 0x006F, 0x0072,
    0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_2EC8460DB2FA: [u16; 17] = [
    0x004Du16, 0x0073, 0x0069, 0x0054, 0x0072, 0x0075, 0x0065, 0x0041, 0x0064, 0x006D,
    0x0069, 0x006E, 0x0055, 0x0073, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_30F98B04A329: [u16; 16] = [
    0x0050u16, 0x0072, 0x0069, 0x006E, 0x0074, 0x0048, 0x006F, 0x006F, 0x0064, 0x0046,
    0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_31036DDF8087: [u16; 15] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0031, 0x0036, 0x0046, 0x006F,
    0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_35994919B7AB: [u16; 15] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0036, 0x0034, 0x0046, 0x006F,
    0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_3655D567E885: [u16; 134] = [
    0x0043u16, 0x0052, 0x0045, 0x0041, 0x0054, 0x0045, 0x0020, 0x0054, 0x0041, 0x0042,
    0x004C, 0x0045, 0x0020, 0x0060, 0x005F, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065,
    0x0072, 0x0074, 0x0079, 0x0060, 0x0020, 0x0028, 0x0020, 0x0060, 0x005F, 0x0050,
    0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0060, 0x0020, 0x0043,
    0x0048, 0x0041, 0x0052, 0x0028, 0x0035, 0x0036, 0x0029, 0x0020, 0x004E, 0x004F,
    0x0054, 0x0020, 0x004E, 0x0055, 0x004C, 0x004C, 0x0020, 0x0054, 0x0045, 0x004D,
    0x0050, 0x004F, 0x0052, 0x0041, 0x0052, 0x0059, 0x002C, 0x0020, 0x0060, 0x0056,
    0x0061, 0x006C, 0x0075, 0x0065, 0x0060, 0x0020, 0x0043, 0x0048, 0x0041, 0x0052,
    0x0028, 0x0039, 0x0038, 0x0029, 0x0020, 0x004E, 0x004F, 0x0054, 0x0020, 0x004E,
    0x0055, 0x004C, 0x004C, 0x0020, 0x0054, 0x0045, 0x004D, 0x0050, 0x004F, 0x0052,
    0x0041, 0x0052, 0x0059, 0x0020, 0x0050, 0x0052, 0x0049, 0x004D, 0x0041, 0x0052,
    0x0059, 0x0020, 0x004B, 0x0045, 0x0059, 0x0020, 0x0060, 0x005F, 0x0050, 0x0072,
    0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0060, 0x0029, 0x0020, 0x0048,
    0x004F, 0x004C, 0x0044, 0x0000,
];
pub static RUSTCONV_WSTR_393285088A26: [u16; 10] = [0x0056u16, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x004E, 0x0054, 0x0000];
pub static RUSTCONV_WSTR_3C3E09081183: [u16; 11] = [
    0x0044u16, 0x0065, 0x0066, 0x0043, 0x006F, 0x006D, 0x0070, 0x0061, 0x006E, 0x0079,
    0x0000,
];
pub static RUSTCONV_WSTR_3C40C364AEC0: [u16; 11] = [
    0x0076u16, 0x0032, 0x002E, 0x0030, 0x002E, 0x0035, 0x0030, 0x0037, 0x0032, 0x0037,
    0x0000,
];
pub static RUSTCONV_WSTR_3E8D92FAB3AF: [u16; 18] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x004D, 0x0065, 0x006E,
    0x0075, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_3F189E85E00F: [u16; 52] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x0060, 0x0056, 0x0061,
    0x006C, 0x0075, 0x0065, 0x0060, 0x0020, 0x0046, 0x0052, 0x004F, 0x004D, 0x0020,
    0x0060, 0x005F, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079,
    0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x005F,
    0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0060, 0x003D,
    0x003F, 0x0000,
];
pub static RUSTCONV_WSTR_3FADBF9965B5: [u16; 7] = [0x004Du16, 0x0073, 0x0069, 0x0078, 0x0036, 0x0034, 0x0000];
pub static RUSTCONV_WSTR_4078C333E5C7: [u16; 17] = [
    0x0053u16, 0x0065, 0x0072, 0x0076, 0x0069, 0x0063, 0x0065, 0x0050, 0x0061, 0x0063,
    0x006B, 0x004C, 0x0065, 0x0076, 0x0065, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_408B1D660964: [u16; 59] = [
    0x0049u16, 0x004E, 0x0053, 0x0045, 0x0052, 0x0054, 0x0020, 0x0049, 0x004E, 0x0054,
    0x004F, 0x0020, 0x0060, 0x005F, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072,
    0x0074, 0x0079, 0x0060, 0x0020, 0x0028, 0x0060, 0x005F, 0x0050, 0x0072, 0x006F,
    0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0060, 0x002C, 0x0060, 0x0056, 0x0061,
    0x006C, 0x0075, 0x0065, 0x0060, 0x0029, 0x0020, 0x0056, 0x0041, 0x004C, 0x0055,
    0x0045, 0x0053, 0x0020, 0x0028, 0x003F, 0x002C, 0x003F, 0x0029, 0x0000,
];
pub static RUSTCONV_WSTR_4837743AC99A: [u16; 43] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x004E,
    0x0045, 0x0054, 0x0020, 0x0046, 0x0072, 0x0061, 0x006D, 0x0065, 0x0077, 0x006F,
    0x0072, 0x006B, 0x0020, 0x0053, 0x0065, 0x0074, 0x0075, 0x0070, 0x005C, 0x004E,
    0x0044, 0x0050, 0x0000,
];
pub static RUSTCONV_WSTR_49A34BB080EB: [u16; 5] = [0x0044u16, 0x0061, 0x0074, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_4C94DEC0CE8B: [u16; 14] = [
    0x0044u16, 0x0065, 0x0073, 0x006B, 0x0074, 0x006F, 0x0070, 0x0046, 0x006F, 0x006C,
    0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_4DF3FB5CC3FC: [u16; 14] = [
    0x0053u16, 0x0074, 0x0061, 0x0072, 0x0074, 0x0075, 0x0070, 0x0046, 0x006F, 0x006C,
    0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_51800BF3DC0F: [u16; 20] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0046, 0x0069, 0x006C, 0x0065,
    0x0073, 0x0036, 0x0034, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_51F5C23FE32F: [u16; 60] = [
    0x0055u16, 0x0050, 0x0044, 0x0041, 0x0054, 0x0045, 0x0020, 0x0060, 0x005F, 0x0050,
    0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0060, 0x0020, 0x0053,
    0x0045, 0x0054, 0x0020, 0x0060, 0x0056, 0x0061, 0x006C, 0x0075, 0x0065, 0x0060,
    0x0020, 0x003D, 0x0020, 0x003F, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045,
    0x0020, 0x0060, 0x005F, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074,
    0x0079, 0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_5241116E8CC7: [u16; 13] = [
    0x0057u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0042, 0x0075, 0x0069,
    0x006C, 0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_54FA705EE0B3: [u16; 10] = [0x0043u16, 0x006F, 0x006C, 0x006F, 0x0072, 0x0042, 0x0069, 0x0074, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_55AC255CB7A4: [u16; 15] = [
    0x0050u16, 0x0068, 0x0079, 0x0073, 0x0069, 0x0063, 0x0061, 0x006C, 0x004D, 0x0065,
    0x006D, 0x006F, 0x0072, 0x0079, 0x0000,
];
pub static RUSTCONV_WSTR_5926D68261C3: [u16; 16] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0044, 0x0069, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_5A214A5C86BB: [u16; 4] = [0x0041u16, 0x0072, 0x006D, 0x0000];
pub static RUSTCONV_WSTR_5BF88978611D: [u16; 13] = [
    0x0052u16, 0x0065, 0x0063, 0x0065, 0x006E, 0x0074, 0x0046, 0x006F, 0x006C, 0x0064,
    0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_5E9E6DB80E5F: [u16; 8] = [0x0053u16, 0x0063, 0x0072, 0x0065, 0x0065, 0x006E, 0x0059, 0x0000];
pub static RUSTCONV_WSTR_60864AAE2645: [u16; 2] = [0x0031u16, 0x0000];
pub static RUSTCONV_WSTR_62858B8A8512: [u16; 8] = [0x0055u16, 0x0073, 0x0065, 0x0072, 0x0053, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_62ADA5551971: [u16; 13] = [
    0x0043u16, 0x006F, 0x006D, 0x0070, 0x0075, 0x0074, 0x0065, 0x0072, 0x004E, 0x0061,
    0x006D, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_6371895B2B91: [u16; 11] = [
    0x0054u16, 0x0065, 0x006D, 0x0070, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072,
    0x0000,
];
pub static RUSTCONV_WSTR_64D190C4CC6D: [u16; 57] = [
    0x0055u16, 0x0050, 0x0044, 0x0041, 0x0054, 0x0045, 0x0020, 0x0060, 0x005F, 0x0050,
    0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0060, 0x0020, 0x0053,
    0x0045, 0x0054, 0x0020, 0x0060, 0x0056, 0x0061, 0x006C, 0x0075, 0x0065, 0x0060,
    0x0020, 0x003D, 0x0020, 0x003F, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045,
    0x0020, 0x0060, 0x005F, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074,
    0x0079, 0x0060, 0x0020, 0x003D, 0x0020, 0x003F, 0x0000,
];
pub static RUSTCONV_WSTR_66BDEFF5AA59: [u16; 10] = [0x0056u16, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0039, 0x0058, 0x0000];
pub static RUSTCONV_WSTR_69A283E639E4: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_6AC3419A3E2E: [u16; 25] = [
    0x005Cu16, 0x0056, 0x0061, 0x0072, 0x0046, 0x0069, 0x006C, 0x0065, 0x0049, 0x006E,
    0x0066, 0x006F, 0x005C, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x006C, 0x0061,
    0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_6C93C0D852B5: [u16; 16] = [
    0x0046u16, 0x0061, 0x0076, 0x006F, 0x0072, 0x0069, 0x0074, 0x0065, 0x0073, 0x0046,
    0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_6D1579B9C364: [u16; 15] = [
    0x0050u16, 0x0072, 0x006F, 0x0064, 0x0075, 0x0063, 0x0074, 0x0056, 0x0065, 0x0072,
    0x0073, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_6DB510D40DE8: [u16; 53] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x0060, 0x0056, 0x0061,
    0x006C, 0x0075, 0x0065, 0x0060, 0x0020, 0x0046, 0x0052, 0x004F, 0x004D, 0x0020,
    0x0060, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0060,
    0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0050, 0x0072,
    0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079, 0x0060, 0x003D, 0x0027, 0x0025,
    0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_71E9245005D8: [u16; 12] = [
    0x0046u16, 0x006F, 0x006E, 0x0074, 0x0073, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_741F485113D7: [u16; 4] = [0x0078u16, 0x0036, 0x0034, 0x0000];
pub static RUSTCONV_WSTR_75AB4624151C: [u16; 49] = [
    0x0044u16, 0x0045, 0x004C, 0x0045, 0x0054, 0x0045, 0x0020, 0x0046, 0x0052, 0x004F,
    0x004D, 0x0020, 0x0060, 0x005F, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072,
    0x0074, 0x0079, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020,
    0x0060, 0x005F, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065, 0x0072, 0x0074, 0x0079,
    0x0060, 0x0020, 0x003D, 0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_77426E40C23A: [u16; 10] = [0x0041u16, 0x0064, 0x006D, 0x0069, 0x006E, 0x0055, 0x0073, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_7BD71B7E353E: [u16; 22] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0044, 0x0069, 0x0072, 0x0020, 0x0028, 0x0078, 0x0038, 0x0036,
    0x0029, 0x0000,
];
pub static RUSTCONV_WSTR_7C445E840EBC: [u16; 12] = [
    0x0050u16, 0x0072, 0x006F, 0x0064, 0x0075, 0x0063, 0x0074, 0x0043, 0x006F, 0x0064,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_86EA5177DC64: [u16; 16] = [
    0x0056u16, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0044, 0x0061, 0x0074,
    0x0061, 0x0062, 0x0061, 0x0073, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_86EB4125ED8F: [u16; 19] = [
    0x004Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0041, 0x0070, 0x0070, 0x0044, 0x0061,
    0x0074, 0x0061, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_87E3AF2B1E4F: [u16; 12] = [
    0x005Cu16, 0x0049, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072,
    0x005C, 0x0000,
];
pub static RUSTCONV_WSTR_87FCD5F38FE8: [u16; 21] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0046, 0x0069, 0x006C, 0x0065,
    0x0073, 0x0044, 0x0069, 0x0072, 0x0020, 0x0028, 0x0078, 0x0038, 0x0036, 0x0029,
    0x0000,
];
pub static RUSTCONV_WSTR_8C5952651600: [u16; 11] = [
    0x0050u16, 0x0072, 0x0069, 0x0076, 0x0069, 0x006C, 0x0065, 0x0067, 0x0065, 0x0064,
    0x0000,
];
pub static RUSTCONV_WSTR_8C6A00F67022: [u16; 6] = [0x0041u16, 0x004D, 0x0044, 0x0036, 0x0034, 0x0000];
pub static RUSTCONV_WSTR_9257D048D9C5: [u16; 19] = [
    0x004Du16, 0x0073, 0x0069, 0x0052, 0x0075, 0x006E, 0x006E, 0x0069, 0x006E, 0x0067,
    0x0045, 0x006C, 0x0065, 0x0076, 0x0061, 0x0074, 0x0065, 0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_925AE86666EC: [u16; 13] = [
    0x0050u16, 0x0072, 0x006F, 0x0064, 0x0075, 0x0063, 0x0074, 0x0053, 0x0074, 0x0061,
    0x0074, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_96ECBC222E74: [u16; 15] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0046, 0x0069, 0x006C, 0x0065,
    0x0073, 0x0044, 0x0069, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_9CBA738E73EB: [u16; 18] = [
    0x0057u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x0049, 0x006E,
    0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_9D83358D2EE3: [u16; 16] = [
    0x0053u16, 0x0074, 0x0061, 0x0072, 0x0074, 0x004D, 0x0065, 0x006E, 0x0075, 0x0046,
    0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_A0C3640A807F: [u16; 25] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065,
    0x0072, 0x0074, 0x0079, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_A556F0F7AD3F: [u16; 17] = [
    0x0041u16, 0x0064, 0x006D, 0x0069, 0x006E, 0x0054, 0x006F, 0x006F, 0x006C, 0x0073,
    0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_A58CEED4AAE3: [u16; 12] = [
    0x0043u16, 0x004F, 0x004D, 0x0050, 0x0041, 0x004E, 0x0059, 0x004E, 0x0041, 0x004D,
    0x0045, 0x0000,
];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_AAE1D5EC463F: [u16; 21] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0036, 0x0034, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072,
    0x0000,
];
pub static RUSTCONV_WSTR_AF16570DFF31: [u16; 16] = [
    0x0041u16, 0x0064, 0x006D, 0x0069, 0x006E, 0x0050, 0x0072, 0x006F, 0x0070, 0x0065,
    0x0072, 0x0074, 0x0069, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_B5EA829F87E0: [u16; 25] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x002E,
    0x004E, 0x0045, 0x0054, 0x005C, 0x0046, 0x0072, 0x0061, 0x006D, 0x0065, 0x0077,
    0x006F, 0x0072, 0x006B, 0x005C, 0x0000,
];
pub static RUSTCONV_WSTR_B7468C4C7F43: [u16; 11] = [
    0x0041u16, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0054, 0x0065, 0x0078, 0x0074,
    0x0000,
];
pub static RUSTCONV_WSTR_B7FC02907B1F: [u16; 2] = [0x005Cu16, 0x0000];
pub static RUSTCONV_WSTR_BCE3B5DFCEFE: [u16; 16] = [
    0x0052u16, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072, 0x0065, 0x0064,
    0x004F, 0x0077, 0x006E, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_BDBB73CDF3CE: [u16; 5] = [0x0054u16, 0x0069, 0x006D, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_BF93F6BBEE91: [u16; 14] = [
    0x0041u16, 0x0070, 0x0070, 0x0044, 0x0061, 0x0074, 0x0061, 0x0046, 0x006F, 0x006C,
    0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_C1AFF8F0DCCA: [u16; 18] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0046, 0x0069, 0x006C, 0x0065,
    0x0073, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_C4597987CE72: [u16; 8] = [0x0049u16, 0x006E, 0x0074, 0x0065, 0x006C, 0x0036, 0x0034, 0x0000];
pub static RUSTCONV_WSTR_C6D4316AE3DE: [u16; 45] = [
    0x0053u16, 0x004F, 0x0046, 0x0054, 0x0057, 0x0041, 0x0052, 0x0045, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x004D,
    0x0053, 0x0020, 0x0053, 0x0065, 0x0074, 0x0075, 0x0070, 0x0020, 0x0028, 0x0041,
    0x0043, 0x004D, 0x0045, 0x0029, 0x005C, 0x0055, 0x0073, 0x0065, 0x0072, 0x0020,
    0x0049, 0x006E, 0x0066, 0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_C6E5E1ABDA3F: [u16; 11] = [
    0x007Bu16, 0x007B, 0x0025, 0x0073, 0x003A, 0x0020, 0x007D, 0x007D, 0x0025, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_C706467B9100: [u16; 49] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x0060, 0x004D, 0x0065,
    0x0073, 0x0073, 0x0061, 0x0067, 0x0065, 0x0060, 0x0020, 0x0046, 0x0052, 0x004F,
    0x004D, 0x0020, 0x0060, 0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x0060, 0x0020,
    0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0045, 0x0072, 0x0072,
    0x006F, 0x0072, 0x0060, 0x0020, 0x003D, 0x0020, 0x0025, 0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_C92C0560B6AA: [u16; 10] = [0x004Cu16, 0x006F, 0x0067, 0x006F, 0x006E, 0x0055, 0x0073, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_C9E8EC8EE987: [u16; 17] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x004C, 0x0061, 0x006E, 0x0067,
    0x0075, 0x0061, 0x0067, 0x0065, 0x0049, 0x0044, 0x0000,
];
pub static RUSTCONV_WSTR_CC1CB5F4321A: [u16; 12] = [
    0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0050, 0x0061, 0x0074,
    0x0068, 0x0000,
];
pub static RUSTCONV_WSTR_CE5203B7F1B9: [u16; 12] = [
    0x0056u16, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x004E, 0x0054, 0x0036,
    0x0034, 0x0000,
];
pub static RUSTCONV_WSTR_D1BAC0F89B9D: [u16; 8] = [0x0044u16, 0x0065, 0x0066, 0x004E, 0x0061, 0x006D, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_DA8F2A71F4BC: [u16; 14] = [
    0x0057u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0056, 0x006F, 0x006C,
    0x0075, 0x006D, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_DAD5EA5B1C0C: [u16; 20] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0041, 0x0070, 0x0070, 0x0044,
    0x0061, 0x0074, 0x0061, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_DDE2FA89687F: [u16; 40] = [
    0x005Cu16, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0049, 0x006E, 0x0066, 0x006F, 0x005C, 0x0025, 0x0030, 0x0034, 0x0078,
    0x0025, 0x0030, 0x0034, 0x0078, 0x005C, 0x0050, 0x0072, 0x006F, 0x0064, 0x0075,
    0x0063, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_DFE522255E55: [u16; 11] = [
    0x0066u16, 0x0075, 0x0073, 0x0069, 0x006F, 0x006E, 0x002E, 0x0064, 0x006C, 0x006C,
    0x0000,
];
pub static RUSTCONV_WSTR_E07EB72EF586: [u16; 10] = [0x0076u16, 0x0034, 0x005C, 0x0043, 0x006C, 0x0069, 0x0065, 0x006E, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_E1FE224C0686: [u16; 42] = [
    0x0053u16, 0x004F, 0x0046, 0x0054, 0x0057, 0x0041, 0x0052, 0x0045, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_E5C7F42CCCFB: [u16; 14] = [
    0x0057u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0046, 0x006F, 0x006C,
    0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_EAA5A70AD8CC: [u16; 13] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0046, 0x006F, 0x006C, 0x0064,
    0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_F3D9C0C4B625: [u16; 17] = [
    0x004Fu16, 0x0072, 0x0069, 0x0067, 0x0069, 0x006E, 0x0061, 0x006C, 0x0044, 0x0061,
    0x0074, 0x0061, 0x0062, 0x0061, 0x0073, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_F6FB2E66D843: [u16; 10] = [0x0049u16, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_F82E64E70394: [u16; 45] = [
    0x0053u16, 0x004F, 0x0046, 0x0054, 0x0057, 0x0041, 0x0052, 0x0045, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x004E, 0x0054, 0x005C,
    0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072,
    0x0073, 0x0069, 0x006F, 0x006E, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_E33B3893A772: [u16; 41] = [
    0x0044u16, 0x0045, 0x0042, 0x0055, 0x0047, 0x003A, 0x0020, 0x0045, 0x0072, 0x0072,
    0x006F, 0x0072, 0x0020, 0x005B, 0x0031, 0x005D, 0x003A, 0x0020, 0x0020, 0x0041,
    0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0020, 0x006E, 0x006F, 0x0074, 0x0020,
    0x0066, 0x006F, 0x0075, 0x006E, 0x0064, 0x003A, 0x0020, 0x005B, 0x0032, 0x005D,
    0x0000,
];

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_39 {
    pub id: ::core::ffi::c_int,
    pub text: *const WCHAR,
}

pub static mut INSTALLPROPERTY_PRODUCTNAMEW: [WCHAR; 12] = [
    'P' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'm' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_LOCALPACKAGEW: [WCHAR; 13] = [
    'L' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'P' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'g' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut internal_errors: [C2RustUnnamed_39; 2] =
    [
        C2RustUnnamed_39 {
            id: 2726 as ::core::ffi::c_int,
            text: RUSTCONV_C2R_WSTR_E33B3893A772.as_ptr() as *const WCHAR,
        },
        C2RustUnnamed_39 {
            id: 0 as ::core::ffi::c_int,
            text: ::core::ptr::null::<WCHAR>(),
        },
    ];

static mut is_64bit: BOOL = (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize
    > ::core::mem::size_of::<::core::ffi::c_int>() as usize)
    as ::core::ffi::c_int;

#[repr(C)]
pub struct lang_codepage {
    pub wLanguage: WORD,
    pub wCodePage: WORD,
}

pub const HID_DOS_PATHS: u32 = 0x1;

pub const SDB_DATABASE_MAIN_SHIM: u32 = 0x80030000;

pub const APPHELP_VALID_RESULT: u32 = 0x10000;

pub const APPHELP_RESULT_FOUND: u32 = 0x40000;

// NOTE: `static const struct { int id; const WCHAR *text; } ...` is truncated in the
// source (no declarator, no initializer), so its table elements cannot be transcribed here.

unsafe extern "C" fn free_feature(feature: *mut MSIFEATURE) {
    let mut item: *mut list = core::ptr::null_mut::<list>();
    let mut cursor: *mut list = core::ptr::null_mut::<list>();
    item = (*feature).Children.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*feature).Children) {
        let mut fl: *mut FeatureList = (item as *mut ::core::ffi::c_char)
            .offset(-(core::mem::offset_of!(FeatureList, entry) as isize))
            as *mut FeatureList;
        list_remove(core::ptr::addr_of_mut!((*fl).entry));
        free(fl as *mut ::core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }
    item = (*feature).Components.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*feature).Components) {
        let mut cl: *mut ComponentList = (item as *mut ::core::ffi::c_char)
            .offset(-(core::mem::offset_of!(ComponentList, entry) as isize))
            as *mut ComponentList;
        list_remove(core::ptr::addr_of_mut!((*cl).entry));
        free(cl as *mut ::core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }
    free((*feature).Feature as *mut ::core::ffi::c_void);
    free((*feature).Feature_Parent as *mut ::core::ffi::c_void);
    free((*feature).Directory as *mut ::core::ffi::c_void);
    free((*feature).Description as *mut ::core::ffi::c_void);
    free((*feature).Title as *mut ::core::ffi::c_void);
    free(feature as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn free_folder(folder: *mut MSIFOLDER) {
    let mut item: *mut list = core::ptr::null_mut::<list>();
    let mut cursor: *mut list = core::ptr::null_mut::<list>();
    item = (*folder).children.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*folder).children) {
        let fl: *mut FolderList = (item as *mut u8)
            .sub(core::mem::offset_of!(FolderList, entry)) as *mut FolderList;
        list_remove(core::ptr::addr_of_mut!((*fl).entry));
        free(fl as *mut core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }
    free((*folder).Parent as *mut core::ffi::c_void);
    free((*folder).Directory as *mut core::ffi::c_void);
    free((*folder).TargetDefault as *mut core::ffi::c_void);
    free((*folder).SourceLongPath as *mut core::ffi::c_void);
    free((*folder).SourceShortPath as *mut core::ffi::c_void);
    free((*folder).ResolvedTarget as *mut core::ffi::c_void);
    free((*folder).ResolvedSource as *mut core::ffi::c_void);
    free(folder as *mut core::ffi::c_void);
}

unsafe extern "C" fn free_extension(ext: *mut MSIEXTENSION) {
    let mut item: *mut list = core::ptr::null_mut::<list>();
    let mut cursor: *mut list = core::ptr::null_mut::<list>();
    item = (*ext).verbs.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*ext).verbs) {
        let mut verb: *mut MSIVERB = LIST_ENTRY!(item, MSIVERB, entry) as *mut MSIVERB;
        list_remove(core::ptr::addr_of_mut!((*verb).entry));
        free((*verb).Verb as *mut core::ffi::c_void);
        free((*verb).Command as *mut core::ffi::c_void);
        free((*verb).Argument as *mut core::ffi::c_void);
        free(verb as *mut core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }
    free((*ext).Extension as *mut core::ffi::c_void);
    free((*ext).ProgIDText as *mut core::ffi::c_void);
    free(ext as *mut core::ffi::c_void);
}

unsafe extern "C" fn free_assembly(assembly: *mut MSIASSEMBLY) {
    free((*assembly).feature as *mut ::core::ffi::c_void);
    free((*assembly).manifest as *mut ::core::ffi::c_void);
    free((*assembly).application as *mut ::core::ffi::c_void);
    free((*assembly).display_name as *mut ::core::ffi::c_void);
    if !(*assembly).tempdir.is_null() {
        RemoveDirectoryW((*assembly).tempdir as LPCWSTR);
    }
    free((*assembly).tempdir as *mut ::core::ffi::c_void);
    free(assembly as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn msi_free_action_script(mut package: *mut MSIPACKAGE, mut script: UINT) {
    let mut i: UINT = 0;
    i = 0 as UINT;
    while i < (*package).script_actions_count[script as usize] as UINT {
        free(
            *(*package).script_actions[script as usize].offset(i as isize)
                as *mut ::core::ffi::c_void,
        );
        i = i.wrapping_add(1);
    }
    free((*package).script_actions[script as usize] as *mut ::core::ffi::c_void);
    (*package).script_actions[script as usize] = ::core::ptr::null_mut::<LPWSTR>();
    (*package).script_actions_count[script as usize] = (0 as UINT) as i32;
}

unsafe extern "C" fn free_package_structures(package: *mut MSIPACKAGE) {
    let mut item: *mut list = ::core::ptr::null_mut::<list>();
    let mut cursor: *mut list = ::core::ptr::null_mut::<list>();
    let mut i: ::core::ffi::c_int = 0;
    item = (*package).features.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).features) {
        let mut feature: *mut MSIFEATURE = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSIFEATURE, entry) as isize),
        ) as *mut MSIFEATURE;
        list_remove(core::ptr::addr_of_mut!((*feature).entry));
        free_feature(feature);
        item = cursor;
        cursor = (*item).next;
    }

    item = (*package).folders.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).folders) {
        let mut folder: *mut MSIFOLDER = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSIFOLDER, entry) as isize),
        ) as *mut MSIFOLDER;
        list_remove(core::ptr::addr_of_mut!((*folder).entry));
        free_folder(folder);
        item = cursor;
        cursor = (*item).next;
    }

    item = (*package).files.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).files) {
        let mut file: *mut MSIFILE = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSIFILE, entry) as isize),
        ) as *mut MSIFILE;

        list_remove(core::ptr::addr_of_mut!((*file).entry));
        free((*file).File as *mut ::core::ffi::c_void);
        free((*file).FileName as *mut ::core::ffi::c_void);
        free((*file).ShortName as *mut ::core::ffi::c_void);
        free((*file).LongName as *mut ::core::ffi::c_void);
        free((*file).Version as *mut ::core::ffi::c_void);
        free((*file).Language as *mut ::core::ffi::c_void);
        if msi_is_global_assembly((*file).Component) != 0 {
            DeleteFileW((*file).TargetPath as LPCWSTR);
        }
        free((*file).TargetPath as *mut ::core::ffi::c_void);
        free(file as *mut ::core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }

    item = (*package).components.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).components) {
        let mut comp: *mut MSICOMPONENT = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSICOMPONENT, entry) as isize),
        ) as *mut MSICOMPONENT;

        list_remove(core::ptr::addr_of_mut!((*comp).entry));
        free((*comp).Component as *mut ::core::ffi::c_void);
        free((*comp).ComponentId as *mut ::core::ffi::c_void);
        free((*comp).Directory as *mut ::core::ffi::c_void);
        free((*comp).Condition as *mut ::core::ffi::c_void);
        free((*comp).KeyPath as *mut ::core::ffi::c_void);
        free((*comp).FullKeypath as *mut ::core::ffi::c_void);
        if !(*comp).assembly.is_null() {
            free_assembly((*comp).assembly);
        }
        free(comp as *mut ::core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }

    item = (*package).filepatches.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).filepatches) {
        let mut patch: *mut MSIFILEPATCH = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSIFILEPATCH, entry) as isize),
        ) as *mut MSIFILEPATCH;

        list_remove(core::ptr::addr_of_mut!((*patch).entry));
        free((*patch).path as *mut ::core::ffi::c_void);
        free(patch as *mut ::core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }

    /* clean up extension, progid, class and verb structures */
    item = (*package).classes.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).classes) {
        let mut cls: *mut MSICLASS = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSICLASS, entry) as isize),
        ) as *mut MSICLASS;

        list_remove(core::ptr::addr_of_mut!((*cls).entry));
        free((*cls).clsid as *mut ::core::ffi::c_void);
        free((*cls).Context as *mut ::core::ffi::c_void);
        free((*cls).Description as *mut ::core::ffi::c_void);
        free((*cls).FileTypeMask as *mut ::core::ffi::c_void);
        free((*cls).IconPath as *mut ::core::ffi::c_void);
        free((*cls).DefInprocHandler as *mut ::core::ffi::c_void);
        free((*cls).DefInprocHandler32 as *mut ::core::ffi::c_void);
        free((*cls).Argument as *mut ::core::ffi::c_void);
        free((*cls).ProgIDText as *mut ::core::ffi::c_void);
        free(cls as *mut ::core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }

    item = (*package).extensions.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).extensions) {
        let mut ext: *mut MSIEXTENSION = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSIEXTENSION, entry) as isize),
        ) as *mut MSIEXTENSION;

        list_remove(core::ptr::addr_of_mut!((*ext).entry));
        free_extension(ext);
        item = cursor;
        cursor = (*item).next;
    }

    item = (*package).progids.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).progids) {
        let mut progid: *mut MSIPROGID = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSIPROGID, entry) as isize),
        ) as *mut MSIPROGID;

        list_remove(core::ptr::addr_of_mut!((*progid).entry));
        free((*progid).ProgID as *mut ::core::ffi::c_void);
        free((*progid).Description as *mut ::core::ffi::c_void);
        free((*progid).IconPath as *mut ::core::ffi::c_void);
        free(progid as *mut ::core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }

    item = (*package).mimes.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).mimes) {
        let mut mt: *mut MSIMIME = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSIMIME, entry) as isize),
        ) as *mut MSIMIME;

        list_remove(core::ptr::addr_of_mut!((*mt).entry));
        free((*mt).suffix as *mut ::core::ffi::c_void);
        free((*mt).clsid as *mut ::core::ffi::c_void);
        free((*mt).ContentType as *mut ::core::ffi::c_void);
        free(mt as *mut ::core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }

    item = (*package).appids.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).appids) {
        let mut appid: *mut MSIAPPID = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSIAPPID, entry) as isize),
        ) as *mut MSIAPPID;

        list_remove(core::ptr::addr_of_mut!((*appid).entry));
        free((*appid).AppID as *mut ::core::ffi::c_void);
        free((*appid).RemoteServerName as *mut ::core::ffi::c_void);
        free((*appid).LocalServer as *mut ::core::ffi::c_void);
        free((*appid).ServiceParameters as *mut ::core::ffi::c_void);
        free((*appid).DllSurrogate as *mut ::core::ffi::c_void);
        free(appid as *mut ::core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }

    item = (*package).sourcelist_info.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).sourcelist_info) {
        let mut info: *mut MSISOURCELISTINFO = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSISOURCELISTINFO, entry) as isize),
        ) as *mut MSISOURCELISTINFO;

        list_remove(core::ptr::addr_of_mut!((*info).entry));
        free((*info).value as *mut ::core::ffi::c_void);
        free(info as *mut ::core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }

    item = (*package).sourcelist_media.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).sourcelist_media) {
        let mut info_0: *mut MSIMEDIADISK = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSIMEDIADISK, entry) as isize),
        ) as *mut MSIMEDIADISK;

        list_remove(core::ptr::addr_of_mut!((*info_0).entry));
        free((*info_0).volume_label as *mut ::core::ffi::c_void);
        free((*info_0).disk_prompt as *mut ::core::ffi::c_void);
        free(info_0 as *mut ::core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }

    i = 0 as ::core::ffi::c_int;
    while i < SCRIPT_MAX as ::core::ffi::c_int {
        msi_free_action_script(package, i as u32);
        i += 1;
    }

    i = 0 as ::core::ffi::c_int;
    while i < (*package).unique_actions_count {
        free(
            *(*package).unique_actions.offset(i as isize) as *mut ::core::ffi::c_void
        );
        i += 1;
    }
    free((*package).unique_actions as *mut ::core::ffi::c_void);

    item = (*package).binaries.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).binaries) {
        let mut binary: *mut MSIBINARY = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSIBINARY, entry) as isize),
        ) as *mut MSIBINARY;

        list_remove(core::ptr::addr_of_mut!((*binary).entry));
        if DeleteFileW((*binary).tmpfile as LPCWSTR) == 0 {
            ERR!(
                "failed to delete %s (%lu)\n",
                debugstr_w((*binary).tmpfile as LPCWSTR),
                GetLastError()
            );
        }
        free((*binary).source as *mut ::core::ffi::c_void);
        free((*binary).tmpfile as *mut ::core::ffi::c_void);
        free(binary as *mut ::core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }

    item = (*package).cabinet_streams.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).cabinet_streams) {
        let mut cab: *mut MSICABINETSTREAM = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSICABINETSTREAM, entry) as isize),
        ) as *mut MSICABINETSTREAM;

        list_remove(core::ptr::addr_of_mut!((*cab).entry));
        IStorage_Release((*cab).storage);
        free((*cab).stream as *mut ::core::ffi::c_void);
        free(cab as *mut ::core::ffi::c_void);
        item = cursor;
        cursor = (*item).next;
    }

    item = (*package).patches.next;
    cursor = (*item).next;
    while item != core::ptr::addr_of_mut!((*package).patches) {
        let mut patch: *mut MSIPATCHINFO = (item as *mut u8).offset(
            -(core::mem::offset_of!(MSIPATCHINFO, entry) as isize),
        ) as *mut MSIPATCHINFO;

        list_remove(core::ptr::addr_of_mut!((*patch).entry));
        if (*patch).delete_on_close != 0
            && DeleteFileW((*patch).localfile as LPCWSTR) == 0
        {
            ERR!(
                "failed to delete %s (%lu)\n",
                debugstr_w((*patch).localfile as LPCWSTR),
                GetLastError()
            );
        }
        msi_free_patchinfo((patch as *mut ::core::ffi::c_void).cast());
        item = cursor;
        cursor = (*item).next;
    }

    free((*package).PackagePath as *mut ::core::ffi::c_void);
    free((*package).ProductCode as *mut ::core::ffi::c_void);
    free((*package).ActionFormat as *mut ::core::ffi::c_void);
    free((*package).LastAction as *mut ::core::ffi::c_void);
    free((*package).LastActionTemplate as *mut ::core::ffi::c_void);
    free((*package).langids as *mut ::core::ffi::c_void);

    /* cleanup control event subscriptions */
    msi_event_cleanup_all_subscriptions(package);
}

unsafe extern "C" fn MSI_FreePackage(arg: *mut MSIOBJECTHDR) {
    let package: *mut MSIPACKAGE = arg as *mut MSIPACKAGE;

    if !(*package).dialog.is_null() {
        msi_dialog_destroy((*package).dialog as _);
    }

    msiobj_release(&raw mut (*(*package).db).hdr);
    free_package_structures(package);
    CloseHandle((*package).log_file);
    if (*package).rpc_server_started() != 0 {
        RpcServerUnregisterIf(s_IWineMsiRemote_v0_0_s_ifspec, core::ptr::null_mut(), FALSE);
    }
    // rpc_handle is process-wide: it is freed at DLL detach, not with the first package
    // to close, which left any other open package with a dangling binding (Wine d1c23af1)
    if !(*package).custom_server_32_process.is_null() {
        custom_stop_server((*package).custom_server_32_process, (*package).custom_server_32_pipe);
    }
    if !(*package).custom_server_64_process.is_null() {
        custom_stop_server((*package).custom_server_64_process, (*package).custom_server_64_pipe);
    }

    if (*package).delete_on_close != 0 {
        DeleteFileW((*package).localfile);
    }
    free((*package).localfile as *mut core::ffi::c_void);
    MSI_ProcessMessage(core::ptr::null_mut(), INSTALLMESSAGE_TERMINATE, core::ptr::null_mut());
}

unsafe extern "C" fn create_temp_property_table(package: *mut MSIPACKAGE) -> UINT {
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rc: UINT;

    rc = MSI_DatabaseOpenViewW((*package).db, RUSTCONV_WSTR_3655D567E885.as_ptr(), &raw mut view);
    if rc != ERROR_SUCCESS {
        return rc;
    }

    rc = MSI_ViewExecute(view, core::ptr::null_mut());
    MSI_ViewClose(view);
    msiobj_release(&raw mut (*view).hdr);
    return rc;
}
#[no_mangle]
pub unsafe extern "C" fn msi_clone_properties(db: *mut MSIDATABASE) -> UINT {
    let mut view_select: *mut MSIQUERY = core::ptr::null_mut();
    let mut rc: UINT;

    rc = MSI_DatabaseOpenViewW(db, RUSTCONV_WSTR_A0C3640A807F.as_ptr(), core::ptr::addr_of_mut!(view_select));
    if rc != ERROR_SUCCESS {
        return rc;
    }

    rc = MSI_ViewExecute(view_select, core::ptr::null_mut());
    if rc != ERROR_SUCCESS {
        MSI_ViewClose(view_select);
        msiobj_release(core::ptr::addr_of_mut!((*view_select).hdr));
        return rc;
    }

    while 1 != 0 {
        let mut view_insert: *mut MSIQUERY = core::ptr::null_mut();
        let mut view_update: *mut MSIQUERY = core::ptr::null_mut();
        let mut rec_select: *mut MSIRECORD = core::ptr::null_mut();

        rc = MSI_ViewFetch(view_select, core::ptr::addr_of_mut!(rec_select));
        if rc != ERROR_SUCCESS {
            break;
        }

        rc = MSI_DatabaseOpenViewW(db, RUSTCONV_WSTR_408B1D660964.as_ptr(), core::ptr::addr_of_mut!(view_insert));
        if rc != ERROR_SUCCESS {
            msiobj_release(core::ptr::addr_of_mut!((*rec_select).hdr));
            continue;
        }

        rc = MSI_ViewExecute(view_insert, rec_select);
        MSI_ViewClose(view_insert);
        msiobj_release(core::ptr::addr_of_mut!((*view_insert).hdr));
        if rc != ERROR_SUCCESS {
            let mut rec_update: *mut MSIRECORD = core::ptr::null_mut();

            rc = MSI_DatabaseOpenViewW(db, RUSTCONV_WSTR_64D190C4CC6D.as_ptr(), core::ptr::addr_of_mut!(view_update));
            if rc != ERROR_SUCCESS {
                WARN!("open view failed %u\n", rc);
                msiobj_release(core::ptr::addr_of_mut!((*rec_select).hdr));
                continue;
            }

            rec_update = MSI_CreateRecord(2);
            MSI_RecordCopyField(rec_select, 1, rec_update, 2);
            MSI_RecordCopyField(rec_select, 2, rec_update, 1);
            rc = MSI_ViewExecute(view_update, rec_update);
            if rc != ERROR_SUCCESS {
                WARN!("update failed %u\n", rc);
            }

            MSI_ViewClose(view_update);
            msiobj_release(core::ptr::addr_of_mut!((*view_update).hdr));
            msiobj_release(core::ptr::addr_of_mut!((*rec_update).hdr));
        }

        msiobj_release(core::ptr::addr_of_mut!((*rec_select).hdr));
    }

    MSI_ViewClose(view_select);
    msiobj_release(core::ptr::addr_of_mut!((*view_select).hdr));
    return rc;
}

unsafe extern "C" fn set_installed_prop(package: *mut MSIPACKAGE) -> UINT {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut r: UINT;

    if (*package).ProductCode.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    r = MSIREG_OpenUninstallKey(
        (*package).ProductCode as *const WCHAR,
        (*package).platform,
        core::ptr::addr_of_mut!(hkey),
        (FALSE) as BOOL,
    );
    if r == ERROR_SUCCESS as UINT {
        RegCloseKey(hkey);
        msi_set_property(
            (*package).db,
            RUSTCONV_WSTR_F6FB2E66D843.as_ptr(),
            RUSTCONV_WSTR_60864AAE2645.as_ptr(),
            -(1 as core::ffi::c_int),
        );
    }
    return r;
}

unsafe extern "C" fn set_user_sid_prop(package: *mut MSIPACKAGE) -> UINT {
    let mut r#use: SID_NAME_USE = 0 as SID_NAME_USE;
    let mut user_name: LPWSTR = core::ptr::null_mut();
    let mut sid_str: LPWSTR = core::ptr::null_mut();
    let mut dom: LPWSTR = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut dom_size: DWORD = 0;
    let mut psid: PSID = core::ptr::null_mut();
    let mut r: UINT = ERROR_FUNCTION_FAILED;

    size = 0;
    GetUserNameW(core::ptr::null_mut(), core::ptr::addr_of_mut!(size));

    user_name = malloc(
        ((size + 1) as usize) * core::mem::size_of::<WCHAR>(),
    ) as LPWSTR;
    if user_name.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    'done: {
        if GetUserNameW(user_name, core::ptr::addr_of_mut!(size)) == 0 {
            break 'done;
        }

        size = 0;
        dom_size = 0;
        LookupAccountNameW(
            core::ptr::null(),
            user_name as LPCWSTR,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(size),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(dom_size),
            core::ptr::addr_of_mut!(r#use),
        );

        psid = malloc(size as usize) as PSID;
        dom = malloc((dom_size as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
        if psid.is_null() || dom.is_null() {
            r = ERROR_OUTOFMEMORY;
            break 'done;
        }

        if LookupAccountNameW(
            core::ptr::null(),
            user_name as LPCWSTR,
            psid,
            core::ptr::addr_of_mut!(size),
            dom,
            core::ptr::addr_of_mut!(dom_size),
            core::ptr::addr_of_mut!(r#use),
        ) == 0
        {
            break 'done;
        }

        if ConvertSidToStringSidW(psid, core::ptr::addr_of_mut!(sid_str)) == 0 {
            break 'done;
        }

        r = msi_set_property(
            (*package).db,
            RUSTCONV_WSTR_62858B8A8512.as_ptr(),
            sid_str as *const WCHAR,
            -1,
        );
    }

    LocalFree(sid_str as HLOCAL);
    free(dom as *mut core::ffi::c_void);
    free(psid as *mut core::ffi::c_void);
    free(user_name as *mut core::ffi::c_void);

    return r;
}

unsafe extern "C" fn get_fusion_filename(package: *mut MSIPACKAGE) -> LPWSTR {
    let mut netsetup: HKEY = core::ptr::null_mut();
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut res: LONG = 0;
    let mut size: DWORD = 0;
    let mut len: DWORD = 0;
    let mut type_0: DWORD = 0;
    let mut windir: [WCHAR; (MAX_PATH) as usize] = [0; (MAX_PATH) as usize];
    let mut path: [WCHAR; (MAX_PATH) as usize] = [0; (MAX_PATH) as usize];
    let mut filename: *mut WCHAR = core::ptr::null_mut();

    res = RegOpenKeyExW(
        HKEY_LOCAL_MACHINE,
        RUSTCONV_WSTR_4837743AC99A.as_ptr(),
        (0) as DWORD,
        (KEY_CREATE_SUB_KEY) as REGSAM,
        core::ptr::addr_of_mut!(netsetup),
    ) as LONG;
    if res != (ERROR_SUCCESS) as LONG {
        return core::ptr::null_mut();
    }

    if RegCreateKeyExW(
        netsetup,
        RUSTCONV_WSTR_E07EB72EF586.as_ptr(),
        (0) as DWORD,
        core::ptr::null_mut(),
        (0) as DWORD,
        (KEY_QUERY_VALUE) as REGSAM,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(hkey),
        core::ptr::null_mut(),
    ) == 0
    {
        size = core::mem::size_of::<[WCHAR; (MAX_PATH) as usize]>() as DWORD;
        if RegQueryValueExW(
            hkey,
            RUSTCONV_WSTR_CC1CB5F4321A.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(type_0),
            core::ptr::addr_of_mut!(path) as *mut WCHAR as LPBYTE,
            core::ptr::addr_of_mut!(size),
        ) == 0
        {
            len = (lstrlenW(core::ptr::addr_of_mut!(path) as *mut WCHAR as LPCWSTR)
                + lstrlenW(RUSTCONV_WSTR_DFE522255E55.as_ptr())
                + (2) as i32) as DWORD;
            filename = malloc(
                (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as *mut WCHAR;
            if filename.is_null() {
                RegCloseKey(hkey); // Wine 542fcc55
                RegCloseKey(netsetup);
                return core::ptr::null_mut();
            }

            lstrcpyW(filename as LPWSTR, core::ptr::addr_of_mut!(path) as *mut WCHAR as LPCWSTR);
            lstrcatW(filename as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
            lstrcatW(filename as LPWSTR, RUSTCONV_WSTR_DFE522255E55.as_ptr());
            if GetFileAttributesW(filename as LPCWSTR) != (INVALID_FILE_ATTRIBUTES) as DWORD {
                if (*__wine_dbch___default).flags as i32
                    & (1 as i32) << __WINE_DBCL_TRACE as i32
                    != 0
                {
                    TRACE!("found %s\n", debugstr_w(filename));
                }
                RegCloseKey(hkey);
                RegCloseKey(netsetup);
                return filename as LPWSTR;
            }
        }
        RegCloseKey(hkey);
    }

    if RegCreateKeyExW(
        netsetup,
        RUSTCONV_WSTR_3C40C364AEC0.as_ptr(),
        (0) as DWORD,
        core::ptr::null_mut(),
        (0) as DWORD,
        (KEY_QUERY_VALUE) as REGSAM,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(hkey),
        core::ptr::null_mut(),
    ) == 0
    {
        RegCloseKey(hkey);
        GetWindowsDirectoryW(core::ptr::addr_of_mut!(windir) as *mut WCHAR as LPWSTR, (MAX_PATH) as UINT);
        len = (lstrlenW(core::ptr::addr_of_mut!(windir) as *mut WCHAR as LPCWSTR)
            + lstrlenW(RUSTCONV_WSTR_B5EA829F87E0.as_ptr())
            + lstrlenW(RUSTCONV_WSTR_3C40C364AEC0.as_ptr())
            + lstrlenW(RUSTCONV_WSTR_DFE522255E55.as_ptr())
            + (3) as i32) as DWORD;
        free(filename as *mut core::ffi::c_void);
        filename = malloc(
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as *mut WCHAR;
        if filename.is_null() {
            return core::ptr::null_mut();
        }

        lstrcpyW(filename as LPWSTR, core::ptr::addr_of_mut!(windir) as *mut WCHAR as LPCWSTR);
        lstrcatW(filename as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
        lstrcatW(filename as LPWSTR, RUSTCONV_WSTR_B5EA829F87E0.as_ptr());
        lstrcatW(filename as LPWSTR, RUSTCONV_WSTR_3C40C364AEC0.as_ptr());
        lstrcatW(filename as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
        lstrcatW(filename as LPWSTR, RUSTCONV_WSTR_DFE522255E55.as_ptr());
        if GetFileAttributesW(filename as LPCWSTR) != (INVALID_FILE_ATTRIBUTES) as DWORD {
            if (*__wine_dbch___default).flags as i32
                & (1 as i32) << __WINE_DBCL_TRACE as i32
                != 0
            {
                TRACE!("found %s\n", debugstr_w(filename));
            }
            RegCloseKey(netsetup);
            return filename as LPWSTR;
        }
    }

    RegCloseKey(netsetup);
    return filename as LPWSTR;
}

unsafe extern "C" fn set_msi_assembly_prop(package: *mut MSIPACKAGE) {
    let mut val_len: UINT = 0;
    let mut size: DWORD = 0;
    let mut handle: DWORD = 0;
    let mut version: LPVOID = core::ptr::null_mut();
    let mut buf: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut fusion: LPWSTR = core::ptr::null_mut();
    let mut verstr: LPWSTR = core::ptr::null_mut();
    let mut translate: *mut lang_codepage = core::ptr::null_mut();

    'done: {
        fusion = get_fusion_filename(package);
        if fusion.is_null() {
            return;
        }

        size = GetFileVersionInfoSizeW(fusion, core::ptr::addr_of_mut!(handle));
        if size == 0 {
            break 'done;
        }

        version = malloc(size as size_t) as LPVOID;
        if version.is_null() {
            break 'done;
        }

        if GetFileVersionInfoW(fusion, handle, size, version) == 0 {
            break 'done;
        }

        if VerQueryValueW(
            version,
            RUSTCONV_WSTR_6AC3419A3E2E.as_ptr(),
            core::ptr::addr_of_mut!(translate) as *mut LPVOID,
            core::ptr::addr_of_mut!(val_len),
        ) == 0
        {
            break 'done;
        }

        swprintf(
            core::ptr::addr_of_mut!(buf) as *mut WCHAR,
            (ARRAY_SIZE!(buf)) as _,
            RUSTCONV_WSTR_DDE2FA89687F.as_ptr(),
            (*translate.offset(0 as isize)).wLanguage as core::ffi::c_int,
            (*translate.offset(0 as isize)).wCodePage as core::ffi::c_int,
        );

        if VerQueryValueW(
            version,
            core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
            core::ptr::addr_of_mut!(verstr) as *mut LPVOID,
            core::ptr::addr_of_mut!(val_len),
        ) == 0
        {
            break 'done;
        }

        if val_len == 0 || verstr.is_null() {
            break 'done;
        }

        msi_set_property(
            (*package).db,
            RUSTCONV_WSTR_2EB06BCFC0DD.as_ptr(),
            verstr as *const WCHAR,
            -1,
        );
    }

    free((fusion).cast());
    free(version);
}

unsafe extern "C" fn set_installer_properties(package: *mut MSIPACKAGE) {
    let mut ptr: *mut WCHAR = core::ptr::null_mut();
    let mut OSVersion: RTL_OSVERSIONINFOEXW = core::mem::zeroed();
    let mut msex: MEMORYSTATUSEX = core::mem::zeroed();
    let mut verval: DWORD = 0;
    let mut len: DWORD = 0;
    let mut type_0: DWORD = 0;
    let mut pth: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut verstr: [WCHAR; 11] = [0; 11];
    let mut bufstr: [WCHAR; 22] = [0; 22];
    let mut dc: HDC = core::ptr::null_mut();
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut username: LPWSTR = core::ptr::null_mut();
    let mut companyname: LPWSTR = core::ptr::null_mut();
    let mut sys_info: SYSTEM_INFO = core::mem::zeroed();
    let mut langid: LANGID = 0;

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_COMMON_APPDATA as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_DAD5EA5B1C0C.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_FAVORITES as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_6C93C0D852B5.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_FONTS as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_71E9245005D8.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_SENDTO as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_2430BA3418DD.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_STARTMENU as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_9D83358D2EE3.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_STARTUP as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_4DF3FB5CC3FC.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_TEMPLATES as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_1115485D2694.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    // a per-machine install (ALLUSERS=1) puts shortcuts on the common desktop (Wine 13d2b5d8)
    let desktop = if msi_get_property_int((*package).db, RUSTCONV_WSTR_1C43BDCFB361.as_ptr(), 0) == 1 {
        CSIDL_COMMON_DESKTOPDIRECTORY as i32
    } else {
        CSIDL_DESKTOP as i32
    };
    SHGetFolderPathW(core::ptr::null_mut(), desktop, core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_4C94DEC0CE8B.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    /* FIXME: set to AllUsers profile path if ALLUSERS is set */
    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_PROGRAMS as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_3E8D92FAB3AF.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_ADMINTOOLS as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_A556F0F7AD3F.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_APPDATA as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_BF93F6BBEE91.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_SYSTEM as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_EAA5A70AD8CC.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);
    msi_set_property((*package).db, RUSTCONV_WSTR_31036DDF8087.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_LOCAL_APPDATA as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_86EB4125ED8F.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_MYPICTURES as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_09B881C45A80.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_PERSONAL as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_1E28339E1FEB.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_WINDOWS as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_E5C7F42CCCFB.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_PRINTHOOD as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_30F98B04A329.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_NETHOOD as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_0A237A9E995A.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_RECENT as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    lstrcatW(core::ptr::addr_of_mut!(pth) as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    msi_set_property((*package).db, RUSTCONV_WSTR_5BF88978611D.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    /* Physical Memory is specified in MB. Using total amount. */
    msex.dwLength = core::mem::size_of::<MEMORYSTATUSEX>() as DWORD;
    GlobalMemoryStatusEx(core::ptr::addr_of_mut!(msex));
    len = swprintf(core::ptr::addr_of_mut!(bufstr) as *mut wchar_t, (ARRAY_SIZE!(bufstr)) as _, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), (msex.ullTotalPhys / 1024 / 1024) as ::core::ffi::c_int) as DWORD;
    msi_set_property((*package).db, RUSTCONV_WSTR_55AC255CB7A4.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, len as ::core::ffi::c_int);

    SHGetFolderPathW(core::ptr::null_mut(), (CSIDL_WINDOWS as i32), core::ptr::null_mut(), 0, core::ptr::addr_of_mut!(pth) as LPWSTR);
    ptr = wcschr(core::ptr::addr_of_mut!(pth) as *mut WCHAR, '\\' as i32 as wchar_t) as *mut WCHAR;
    if !ptr.is_null() {
        *ptr.offset(1 as isize) = 0 as WCHAR;
    }
    msi_set_property((*package).db, RUSTCONV_WSTR_DA8F2A71F4BC.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

    len = GetTempPathW(MAX_PATH, core::ptr::addr_of_mut!(pth) as LPWSTR);
    msi_set_property((*package).db, RUSTCONV_WSTR_6371895B2B91.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, len as ::core::ffi::c_int);

    /* in a wine environment the user is always admin and privileged */
    msi_set_property((*package).db, RUSTCONV_WSTR_77426E40C23A.as_ptr(), RUSTCONV_WSTR_60864AAE2645.as_ptr(), -1);
    msi_set_property((*package).db, RUSTCONV_WSTR_8C5952651600.as_ptr(), RUSTCONV_WSTR_60864AAE2645.as_ptr(), -1);
    msi_set_property((*package).db, RUSTCONV_WSTR_9257D048D9C5.as_ptr(), RUSTCONV_WSTR_60864AAE2645.as_ptr(), -1);
    msi_set_property((*package).db, RUSTCONV_WSTR_2EC8460DB2FA.as_ptr(), RUSTCONV_WSTR_60864AAE2645.as_ptr(), -1);

    /* set the os things */
    OSVersion.dwOSVersionInfoSize = core::mem::size_of::<RTL_OSVERSIONINFOEXW>() as DWORD;
    RtlGetVersion(core::ptr::addr_of_mut!(OSVersion) as PRTL_OSVERSIONINFOW);
    verval = OSVersion.dwMinorVersion.wrapping_add(OSVersion.dwMajorVersion.wrapping_mul(100));
    if verval > 603 {
        verval = 603;
        OSVersion.dwBuildNumber = 9600;
    }
    len = swprintf(core::ptr::addr_of_mut!(verstr) as *mut wchar_t, (ARRAY_SIZE!(verstr)) as _, RUSTCONV_WSTR_69A283E639E4.as_ptr(), verval) as DWORD;
    match OSVersion.dwPlatformId {
        VER_PLATFORM_WIN32_WINDOWS => {
            msi_set_property((*package).db, RUSTCONV_WSTR_66BDEFF5AA59.as_ptr(), core::ptr::addr_of_mut!(verstr) as *mut WCHAR, len as ::core::ffi::c_int);
        }
        VER_PLATFORM_WIN32_NT => {
            msi_set_property((*package).db, RUSTCONV_WSTR_393285088A26.as_ptr(), core::ptr::addr_of_mut!(verstr) as *mut WCHAR, len as ::core::ffi::c_int);
            len = swprintf(core::ptr::addr_of_mut!(bufstr) as *mut wchar_t, (ARRAY_SIZE!(bufstr)) as _, RUSTCONV_WSTR_69A283E639E4.as_ptr(), OSVersion.wProductType as ::core::ffi::c_int) as DWORD;
            msi_set_property((*package).db, RUSTCONV_WSTR_180EAB7E65FC.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, len as ::core::ffi::c_int);
        }
        _ => {}
    }
    len = swprintf(core::ptr::addr_of_mut!(bufstr) as *mut wchar_t, (ARRAY_SIZE!(bufstr)) as _, RUSTCONV_WSTR_69A283E639E4.as_ptr(), OSVersion.dwBuildNumber as ::core::ffi::c_int) as DWORD;
    msi_set_property((*package).db, RUSTCONV_WSTR_5241116E8CC7.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, len as ::core::ffi::c_int);
    len = swprintf(core::ptr::addr_of_mut!(bufstr) as *mut wchar_t, (ARRAY_SIZE!(bufstr)) as _, RUSTCONV_WSTR_69A283E639E4.as_ptr(), OSVersion.wServicePackMajor as ::core::ffi::c_int) as DWORD;
    msi_set_property((*package).db, RUSTCONV_WSTR_4078C333E5C7.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, len as ::core::ffi::c_int);

    len = swprintf(core::ptr::addr_of_mut!(bufstr) as *mut wchar_t, (ARRAY_SIZE!(bufstr)) as _, RUSTCONV_WSTR_141851820EA9.as_ptr(), MSI_MAJORVERSION, MSI_MINORVERSION) as DWORD;
    msi_set_property((*package).db, RUSTCONV_WSTR_1F1BEB682E3B.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, len as ::core::ffi::c_int);
    len = swprintf(core::ptr::addr_of_mut!(bufstr) as *mut wchar_t, (ARRAY_SIZE!(bufstr)) as _, RUSTCONV_WSTR_69A283E639E4.as_ptr(), MSI_MAJORVERSION * 100) as DWORD;
    msi_set_property((*package).db, RUSTCONV_WSTR_86EA5177DC64.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, len as ::core::ffi::c_int);

    RegOpenKeyExW(HKEY_LOCAL_MACHINE as HKEY, RUSTCONV_WSTR_E1FE224C0686.as_ptr(), 0,
        KEY_QUERY_VALUE | KEY_WOW64_64KEY, core::ptr::addr_of_mut!(hkey));

    GetNativeSystemInfo(core::ptr::addr_of_mut!(sys_info));
    len = swprintf(core::ptr::addr_of_mut!(bufstr) as *mut wchar_t, (ARRAY_SIZE!(bufstr)) as _, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), sys_info.wProcessorLevel as ::core::ffi::c_int) as DWORD;
    msi_set_property((*package).db, RUSTCONV_WSTR_243D27BD4597.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, len as ::core::ffi::c_int);
    if sys_info.__bindgen_anon_1.__bindgen_anon_1.wProcessorArchitecture == (PROCESSOR_ARCHITECTURE_INTEL as u16) {
        GetSystemDirectoryW(core::ptr::addr_of_mut!(pth) as LPWSTR, MAX_PATH);
        PathAddBackslashW(core::ptr::addr_of_mut!(pth) as LPWSTR);
        msi_set_property((*package).db, RUSTCONV_WSTR_EAA5A70AD8CC.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

        len = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
        RegQueryValueExW(hkey, RUSTCONV_WSTR_5926D68261C3.as_ptr(), 0 as LPDWORD, core::ptr::addr_of_mut!(type_0), core::ptr::addr_of_mut!(pth) as *mut WCHAR as LPBYTE, core::ptr::addr_of_mut!(len));
        PathAddBackslashW(core::ptr::addr_of_mut!(pth) as LPWSTR);
        msi_set_property((*package).db, RUSTCONV_WSTR_02478FC961A4.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

        len = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
        RegQueryValueExW(hkey, RUSTCONV_WSTR_96ECBC222E74.as_ptr(), 0 as LPDWORD, core::ptr::addr_of_mut!(type_0), core::ptr::addr_of_mut!(pth) as *mut WCHAR as LPBYTE, core::ptr::addr_of_mut!(len));
        PathAddBackslashW(core::ptr::addr_of_mut!(pth) as LPWSTR);
        msi_set_property((*package).db, RUSTCONV_WSTR_C1AFF8F0DCCA.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);
    } else if sys_info.__bindgen_anon_1.__bindgen_anon_1.wProcessorArchitecture == (PROCESSOR_ARCHITECTURE_AMD64 as u16)
        || sys_info.__bindgen_anon_1.__bindgen_anon_1.wProcessorArchitecture == (PROCESSOR_ARCHITECTURE_ARM64 as u16)
    {
        msi_set_property((*package).db, RUSTCONV_WSTR_0F71C3DFF786.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, -1);
        msi_set_property((*package).db, RUSTCONV_WSTR_3FADBF9965B5.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, -1);
        msi_set_property((*package).db, RUSTCONV_WSTR_CE5203B7F1B9.as_ptr(), core::ptr::addr_of_mut!(verstr) as *mut WCHAR, -1);

        GetSystemDirectoryW(core::ptr::addr_of_mut!(pth) as LPWSTR, MAX_PATH);
        PathAddBackslashW(core::ptr::addr_of_mut!(pth) as LPWSTR);
        msi_set_property((*package).db, RUSTCONV_WSTR_35994919B7AB.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

        GetSystemWow64DirectoryW(core::ptr::addr_of_mut!(pth) as LPWSTR, MAX_PATH);
        PathAddBackslashW(core::ptr::addr_of_mut!(pth) as LPWSTR);
        msi_set_property((*package).db, RUSTCONV_WSTR_EAA5A70AD8CC.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

        len = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
        RegQueryValueExW(hkey, RUSTCONV_WSTR_5926D68261C3.as_ptr(), 0 as LPDWORD, core::ptr::addr_of_mut!(type_0), core::ptr::addr_of_mut!(pth) as *mut WCHAR as LPBYTE, core::ptr::addr_of_mut!(len));
        PathAddBackslashW(core::ptr::addr_of_mut!(pth) as LPWSTR);
        msi_set_property((*package).db, RUSTCONV_WSTR_AAE1D5EC463F.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

        len = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
        RegQueryValueExW(hkey, RUSTCONV_WSTR_7BD71B7E353E.as_ptr(), 0 as LPDWORD, core::ptr::addr_of_mut!(type_0), core::ptr::addr_of_mut!(pth) as *mut WCHAR as LPBYTE, core::ptr::addr_of_mut!(len));
        PathAddBackslashW(core::ptr::addr_of_mut!(pth) as LPWSTR);
        msi_set_property((*package).db, RUSTCONV_WSTR_02478FC961A4.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

        len = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
        RegQueryValueExW(hkey, RUSTCONV_WSTR_96ECBC222E74.as_ptr(), 0 as LPDWORD, core::ptr::addr_of_mut!(type_0), core::ptr::addr_of_mut!(pth) as *mut WCHAR as LPBYTE, core::ptr::addr_of_mut!(len));
        PathAddBackslashW(core::ptr::addr_of_mut!(pth) as LPWSTR);
        msi_set_property((*package).db, RUSTCONV_WSTR_51800BF3DC0F.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);

        len = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
        RegQueryValueExW(hkey, RUSTCONV_WSTR_87FCD5F38FE8.as_ptr(), 0 as LPDWORD, core::ptr::addr_of_mut!(type_0), core::ptr::addr_of_mut!(pth) as *mut WCHAR as LPBYTE, core::ptr::addr_of_mut!(len));
        PathAddBackslashW(core::ptr::addr_of_mut!(pth) as LPWSTR);
        msi_set_property((*package).db, RUSTCONV_WSTR_C1AFF8F0DCCA.as_ptr(), core::ptr::addr_of_mut!(pth) as *mut WCHAR, -1);
    }

    RegCloseKey(hkey);

    /* Screen properties. */
    dc = GetDC(0 as HWND);
    len = swprintf(core::ptr::addr_of_mut!(bufstr) as *mut wchar_t, (ARRAY_SIZE!(bufstr)) as _, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), GetDeviceCaps(dc, (HORZRES as i32))) as DWORD;
    msi_set_property((*package).db, RUSTCONV_WSTR_1275BCADD056.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, len as ::core::ffi::c_int);
    len = swprintf(core::ptr::addr_of_mut!(bufstr) as *mut wchar_t, (ARRAY_SIZE!(bufstr)) as _, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), GetDeviceCaps(dc, (VERTRES as i32))) as DWORD;
    msi_set_property((*package).db, RUSTCONV_WSTR_5E9E6DB80E5F.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, len as ::core::ffi::c_int);
    len = swprintf(core::ptr::addr_of_mut!(bufstr) as *mut wchar_t, (ARRAY_SIZE!(bufstr)) as _, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), GetDeviceCaps(dc, (BITSPIXEL as i32))) as DWORD;
    msi_set_property((*package).db, RUSTCONV_WSTR_54FA705EE0B3.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, len as ::core::ffi::c_int);
    ReleaseDC(0 as HWND, dc);

    /* USERNAME and COMPANYNAME */
    username = msi_dup_property((*package).db, RUSTCONV_WSTR_0C01F6FC300A.as_ptr());
    companyname = msi_dup_property((*package).db, RUSTCONV_WSTR_A58CEED4AAE3.as_ptr());

    if (username.is_null() || companyname.is_null())
        && RegOpenKeyW(HKEY_CURRENT_USER as HKEY, RUSTCONV_WSTR_C6D4316AE3DE.as_ptr(), core::ptr::addr_of_mut!(hkey)) == (ERROR_SUCCESS as i32)
    {
        if username.is_null()
            && {
                username = msi_reg_get_val_str(hkey, RUSTCONV_WSTR_D1BAC0F89B9D.as_ptr()) as LPWSTR;
                !username.is_null()
            }
        {
            msi_set_property((*package).db, RUSTCONV_WSTR_0C01F6FC300A.as_ptr(), username as *const WCHAR, -1);
        }
        if companyname.is_null()
            && {
                companyname = msi_reg_get_val_str(hkey, RUSTCONV_WSTR_3C3E09081183.as_ptr()) as LPWSTR;
                !companyname.is_null()
            }
        {
            msi_set_property((*package).db, RUSTCONV_WSTR_A58CEED4AAE3.as_ptr(), companyname as *const WCHAR, -1);
        }
        CloseHandle(hkey as HANDLE);
    }
    if (username.is_null() || companyname.is_null())
        && RegOpenKeyExW(HKEY_LOCAL_MACHINE as HKEY, RUSTCONV_WSTR_F82E64E70394.as_ptr(), 0 as DWORD,
                       KEY_QUERY_VALUE | KEY_WOW64_64KEY, core::ptr::addr_of_mut!(hkey)) == (ERROR_SUCCESS as i32)
    {
        if username.is_null()
            && {
                username = msi_reg_get_val_str(hkey, RUSTCONV_WSTR_BCE3B5DFCEFE.as_ptr()) as LPWSTR;
                !username.is_null()
            }
        {
            msi_set_property((*package).db, RUSTCONV_WSTR_0C01F6FC300A.as_ptr(), username as *const WCHAR, -1);
        }
        if companyname.is_null()
            && {
                companyname = msi_reg_get_val_str(hkey, RUSTCONV_WSTR_2A05774F4BA0.as_ptr()) as LPWSTR;
                !companyname.is_null()
            }
        {
            msi_set_property((*package).db, RUSTCONV_WSTR_A58CEED4AAE3.as_ptr(), companyname as *const WCHAR, -1);
        }
        CloseHandle(hkey as HANDLE);
    }
    free(username as *mut ::core::ffi::c_void);
    free(companyname as *mut ::core::ffi::c_void);

    if set_user_sid_prop(package) != ERROR_SUCCESS {
        ERR!("Failed to set the UserSID property\n");
    }

    set_msi_assembly_prop(package);

    langid = GetUserDefaultLangID();
    len = swprintf(core::ptr::addr_of_mut!(bufstr) as *mut wchar_t, (ARRAY_SIZE!(bufstr)) as _, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), langid as ::core::ffi::c_int) as DWORD;
    msi_set_property((*package).db, RUSTCONV_WSTR_2E451B5C26AC.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, len as ::core::ffi::c_int);

    langid = GetSystemDefaultLangID();
    len = swprintf(core::ptr::addr_of_mut!(bufstr) as *mut wchar_t, (ARRAY_SIZE!(bufstr)) as _, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), langid as ::core::ffi::c_int) as DWORD;
    msi_set_property((*package).db, RUSTCONV_WSTR_C9E8EC8EE987.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, len as ::core::ffi::c_int);

    len = swprintf(core::ptr::addr_of_mut!(bufstr) as *mut wchar_t, (ARRAY_SIZE!(bufstr)) as _, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), MsiQueryProductStateW((*package).ProductCode as LPCWSTR) as ::core::ffi::c_int) as DWORD;
    msi_set_property((*package).db, RUSTCONV_WSTR_925AE86666EC.as_ptr(), core::ptr::addr_of_mut!(bufstr) as *mut WCHAR, len as ::core::ffi::c_int);

    len = 0;
    if GetUserNameW(core::ptr::null_mut(), core::ptr::addr_of_mut!(len)) == 0 && GetLastError() == ERROR_INSUFFICIENT_BUFFER {
        let mut username_0: *mut WCHAR = core::ptr::null_mut();
        username_0 = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if !username_0.is_null() {
            if GetUserNameW(username_0 as LPWSTR, core::ptr::addr_of_mut!(len)) != 0 {
                msi_set_property((*package).db, RUSTCONV_WSTR_C92C0560B6AA.as_ptr(), username_0 as *const WCHAR, (len - 1) as ::core::ffi::c_int);
            }
            free(username_0 as *mut ::core::ffi::c_void);
        }
    }
    len = 0;
    if GetComputerNameW(core::ptr::null_mut(), core::ptr::addr_of_mut!(len)) == 0 && GetLastError() == ERROR_BUFFER_OVERFLOW {
        let mut computername: *mut WCHAR = core::ptr::null_mut();
        computername = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if !computername.is_null() {
            if GetComputerNameW(computername as LPWSTR, core::ptr::addr_of_mut!(len)) != 0 {
                msi_set_property((*package).db, RUSTCONV_WSTR_62ADA5551971.as_ptr(), computername as *const WCHAR, len as ::core::ffi::c_int);
            }
            free(computername as *mut ::core::ffi::c_void);
        }
    }
}

unsafe extern "C" fn alloc_package() -> *mut MSIPACKAGE {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut::<MSIPACKAGE>();
    package = alloc_msiobject(
        MSIHANDLETYPE_PACKAGE as UINT,
        core::mem::size_of::<MSIPACKAGE>() as UINT,
        Some(MSI_FreePackage as unsafe extern "C" fn(*mut MSIOBJECTHDR) -> ()),
    ) as *mut MSIPACKAGE;
    if !package.is_null() {
        list_init(core::ptr::addr_of_mut!((*package).components));
        list_init(core::ptr::addr_of_mut!((*package).features));
        list_init(core::ptr::addr_of_mut!((*package).files));
        list_init(core::ptr::addr_of_mut!((*package).filepatches));
        list_init(core::ptr::addr_of_mut!((*package).tempfiles));
        list_init(core::ptr::addr_of_mut!((*package).folders));
        list_init(core::ptr::addr_of_mut!((*package).subscriptions));
        list_init(core::ptr::addr_of_mut!((*package).appids));
        list_init(core::ptr::addr_of_mut!((*package).classes));
        list_init(core::ptr::addr_of_mut!((*package).mimes));
        list_init(core::ptr::addr_of_mut!((*package).extensions));
        list_init(core::ptr::addr_of_mut!((*package).progids));
        list_init(core::ptr::addr_of_mut!((*package).RunningActions));
        list_init(core::ptr::addr_of_mut!((*package).sourcelist_info));
        list_init(core::ptr::addr_of_mut!((*package).sourcelist_media));
        list_init(core::ptr::addr_of_mut!((*package).patches));
        list_init(core::ptr::addr_of_mut!((*package).binaries));
        list_init(core::ptr::addr_of_mut!((*package).cabinet_streams));
        list_init(core::ptr::addr_of_mut!((*package).drlocators));
    }
    return package;
}

unsafe extern "C" fn load_admin_properties(package: *mut MSIPACKAGE) -> UINT {
    let mut data: *mut BYTE = core::ptr::null_mut();
    let mut r: UINT;
    let mut sz: UINT = 0;

    r = read_stream_data((*(*package).db).storage, RUSTCONV_WSTR_AF16570DFF31.as_ptr(), (FALSE) as BOOL, &raw mut data, &raw mut sz);
    if r != ERROR_SUCCESS {
        return r;
    }

    r = msi_parse_command_line(package, data as *mut WCHAR, (TRUE) as BOOL);

    free(data as *mut core::ffi::c_void);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn msi_adjust_privilege_properties(package: *mut MSIPACKAGE) {
    /* FIXME: this should depend on the user's privileges */
    if msi_get_property_int((*package).db, RUSTCONV_WSTR_1C43BDCFB361.as_ptr(), 0) == 2
    {
        msi_set_property((*package).db, RUSTCONV_WSTR_1C43BDCFB361.as_ptr(), RUSTCONV_WSTR_60864AAE2645.as_ptr(), -1);
    }
    msi_set_property((*package).db, RUSTCONV_WSTR_77426E40C23A.as_ptr(), RUSTCONV_WSTR_60864AAE2645.as_ptr(), -1);
    msi_set_property((*package).db, RUSTCONV_WSTR_8C5952651600.as_ptr(), RUSTCONV_WSTR_60864AAE2645.as_ptr(), -1);
    msi_set_property((*package).db, RUSTCONV_WSTR_9257D048D9C5.as_ptr(), RUSTCONV_WSTR_60864AAE2645.as_ptr(), -1);
    msi_set_property((*package).db, RUSTCONV_WSTR_2EC8460DB2FA.as_ptr(), RUSTCONV_WSTR_60864AAE2645.as_ptr(), -1);
}

#[no_mangle]
pub unsafe extern "C" fn MSI_CreatePackage(db: *mut MSIDATABASE) -> *mut MSIPACKAGE {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut uilevel: [WCHAR; 11] = [0; 11];
    let mut len: i32 = 0;
    let mut r: UINT = 0;

    package = alloc_package();
    if !package.is_null() {
        msiobj_addref(core::ptr::addr_of_mut!((*db).hdr));
        (*package).db = db;

        (*package).LastAction = core::ptr::null_mut();
        (*package).LastActionTemplate = core::ptr::null_mut();
        (*package).LastActionResult = MSI_NULL_INTEGER;
        (*package).WordCount = 0;
        (*package).PackagePath = wcsdup((*db).path) as LPWSTR;

        create_temp_property_table(package);
        msi_clone_properties((*package).db);
        msi_adjust_privilege_properties(package);

        (*package).ProductCode = msi_dup_property((*package).db, RUSTCONV_WSTR_7C445E840EBC.as_ptr()) as LPWSTR;

        set_installer_properties(package);

        (*package).ui_level = gUILevel;
        len = swprintf(
            core::ptr::addr_of_mut!(uilevel) as *mut WCHAR,
            (ARRAY_SIZE!(uilevel)) as _,
            RUSTCONV_WSTR_69A283E639E4.as_ptr(),
            (gUILevel & INSTALLUILEVEL_MASK),
        );
        msi_set_property((*package).db, RUSTCONV_WSTR_25EDECFBD9D5.as_ptr(), core::ptr::addr_of_mut!(uilevel) as *mut WCHAR, len);

        r = msi_load_suminfo_properties(package);
        if r != ERROR_SUCCESS {
            msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
            return core::ptr::null_mut();
        }

        if ((*package).WordCount & (msidbSumInfoSourceTypeAdminImage as u32)) != 0 {
            load_admin_properties(package);
        }

        (*package).log_file = INVALID_HANDLE_VALUE;
        (*package).script = SCRIPT_NONE;
    }
    return package;
}
#[no_mangle]
pub unsafe extern "C" fn msi_download_file(szUrl: LPCWSTR, filename: LPWSTR) -> UINT {
    let mut cache_entry: LPINTERNET_CACHE_ENTRY_INFOW = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut hr: HRESULT = 0;

    /* call will always fail, because size is 0,
     * but will return ERROR_FILE_NOT_FOUND first
     * if the file doesn't exist
     */
    GetUrlCacheEntryInfoW(szUrl, core::ptr::null_mut(), core::ptr::addr_of_mut!(size));
    if GetLastError() != ERROR_FILE_NOT_FOUND {
        cache_entry = malloc(size as usize) as LPINTERNET_CACHE_ENTRY_INFOW;
        if GetUrlCacheEntryInfoW(szUrl, cache_entry, core::ptr::addr_of_mut!(size)) == 0 {
            let error: UINT = GetLastError() as UINT;
            free(cache_entry as *mut core::ffi::c_void);
            return error;
        }

        lstrcpyW(filename, (*cache_entry).lpszLocalFileName as LPCWSTR);
        free(cache_entry as *mut core::ffi::c_void);
        return ERROR_SUCCESS;
    }

    hr = URLDownloadToCacheFileW(
        core::ptr::null_mut(),
        szUrl,
        filename,
        MAX_PATH,
        0,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        WARN!("failed to download %s to cache file\n", debugstr_w(szUrl));
        return ERROR_FUNCTION_FAILED;
    }

    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn msi_create_empty_local_file(mut path: LPWSTR, mut suffix: LPCWSTR) -> UINT {
    let mut time: DWORD = 0;
    let mut len: DWORD = 0;
    let mut i: DWORD = 0;
    let mut offset: DWORD = 0;
    let mut handle: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();
    time = GetTickCount();
    GetWindowsDirectoryW(path, MAX_PATH as UINT);
    lstrcatW(path, RUSTCONV_WSTR_87E3AF2B1E4F.as_ptr() as LPCWSTR);
    CreateDirectoryW(path as LPCWSTR, (core::ptr::null_mut::<core::ffi::c_void>()).cast());
    len = lstrlenW(path as LPCWSTR) as DWORD;
    i = 0 as DWORD;
    while i < 0x10000 as DWORD {
        offset = swprintf(
            path.offset(len as isize),
            (MAX_PATH as DWORD).wrapping_sub(len) as usize,
            RUSTCONV_WSTR_1A1DAE0EED51.as_ptr() as *const u16,
            time.wrapping_add(i) & 0xffff as DWORD,
        ) as DWORD;
        memcpy(
            path.offset(len as isize).offset(offset as isize) as *mut core::ffi::c_void,
            suffix as *const core::ffi::c_void,
            ((lstrlenW(suffix) + 1 as core::ffi::c_int) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        handle = CreateFileW(
            path as LPCWSTR,
            GENERIC_WRITE as DWORD,
            0 as DWORD,
            (core::ptr::null_mut::<core::ffi::c_void>()).cast(),
            CREATE_NEW as DWORD,
            FILE_ATTRIBUTE_NORMAL as DWORD,
            core::ptr::null_mut::<core::ffi::c_void>(),
        );
        if handle != INVALID_HANDLE_VALUE {
            CloseHandle(handle);
            break;
        } else {
            if GetLastError() != ERROR_FILE_EXISTS as DWORD
                && GetLastError() != ERROR_SHARING_VIOLATION as DWORD
            {
                return ERROR_FUNCTION_FAILED as UINT;
            }
            i = i.wrapping_add(1);
        }
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn parse_platform(str: *const WCHAR) -> platform {
    if *str.offset(0 as isize) == 0
        || wcscmp(str, RUSTCONV_WSTR_243D27BD4597.as_ptr()) == 0
    {
        return PLATFORM_INTEL;
    } else if wcscmp(str, RUSTCONV_WSTR_C4597987CE72.as_ptr()) == 0 {
        return PLATFORM_INTEL64;
    } else if wcscmp(str, RUSTCONV_WSTR_741F485113D7.as_ptr()) == 0
        || wcscmp(str, RUSTCONV_WSTR_8C6A00F67022.as_ptr()) == 0
    {
        return PLATFORM_X64;
    } else if wcscmp(str, RUSTCONV_WSTR_5A214A5C86BB.as_ptr()) == 0 {
        return PLATFORM_ARM;
    } else if wcscmp(str, RUSTCONV_WSTR_111D03C7241C.as_ptr()) == 0 {
        return PLATFORM_ARM64;
    }
    return PLATFORM_UNRECOGNIZED;
}

unsafe extern "C" fn parse_suminfo(si: *mut MSISUMMARYINFO, package: *mut MSIPACKAGE) -> UINT {
    let mut template: *mut WCHAR = core::ptr::null_mut();
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut q: *mut WCHAR = core::ptr::null_mut();
    let mut platform: *mut WCHAR = core::ptr::null_mut();
    let mut i: DWORD = 0;
    let mut count: DWORD = 0;

    (*package).version = msi_suminfo_get_int32(si, PID_PAGECOUNT as UINT);

    (*package).platform = PLATFORM_INTEL;

    template = msi_suminfo_dup_string(si, PID_TEMPLATE as UINT);
    if template.is_null() {
        return ERROR_SUCCESS as UINT;
    }

    p = wcschr(template, ';' as WCHAR) as *mut WCHAR;
    if !p.is_null() {
        let fresh = p;
        p = p.offset(1);
        *fresh = 0 as WCHAR;
    }

    platform = template;
    q = wcschr(platform, ',' as WCHAR) as *mut WCHAR;
    if !q.is_null() {
        *q = 0 as WCHAR;
    }
    (*package).platform = parse_platform(platform);
    while (*package).platform as ::core::ffi::c_uint
        == PLATFORM_UNRECOGNIZED as ::core::ffi::c_uint
        && !q.is_null()
    {
        platform = q.offset(1 as isize);
        q = wcschr(platform, ',' as WCHAR) as *mut WCHAR;
        if !q.is_null() {
            *q = 0 as WCHAR;
        }
        (*package).platform = parse_platform(platform);
    }
    if (*package).platform as ::core::ffi::c_uint
        == PLATFORM_UNRECOGNIZED as ::core::ffi::c_uint
    {
        WARN!(
            "unknown platform %s\n",
            debugstr_w(template)
        );
        free(template as *mut ::core::ffi::c_void);
        return ERROR_INSTALL_PLATFORM_UNSUPPORTED as UINT;
    }

    if p.is_null() || *p == 0 {
        free(template as *mut ::core::ffi::c_void);
        return ERROR_SUCCESS as UINT;
    }
    count = 1 as DWORD;
    q = p;
    loop {
        q = wcschr(q, ',' as WCHAR) as *mut WCHAR;
        if q.is_null() {
            break;
        }
        count = count.wrapping_add(1);
        q = q.offset(1);
    }

    (*package).langids = malloc(
        (count as size_t).wrapping_mul(core::mem::size_of::<LANGID>() as size_t),
    ) as *mut LANGID;
    if (*package).langids.is_null() {
        free(template as *mut ::core::ffi::c_void);
        return ERROR_OUTOFMEMORY as UINT;
    }

    i = 0 as DWORD;
    while *p != 0 {
        q = wcschr(p, ',' as WCHAR) as *mut WCHAR;
        if !q.is_null() {
            *q = 0 as WCHAR;
        }
        *(*package).langids.offset(i as isize) = wcstol(
            p,
            core::ptr::null_mut(),
            10 as ::core::ffi::c_int,
        ) as LANGID;
        if q.is_null() {
            break;
        }
        p = q.offset(1 as isize);
        i = i.wrapping_add(1);
    }
    (*package).num_langids = i.wrapping_add(1 as DWORD) as UINT;

    free(template as *mut ::core::ffi::c_void);
    return ERROR_SUCCESS as UINT;
}

/// Whether programs for the package's platform run here. ReactOS' C asks which machine it was built for, and Wine's which one
/// the system runs on; neither says whether an image for ARM64 has what x86 and x64 programs need.
// nolint: cfg-vs-c -- GetMachineTypeAttributes draws the line between architectures
unsafe fn validate_package_platform(/* nolint: version-vs-c */ platform: platform) -> bool {
    extern "system" {
        fn GetMachineTypeAttributes(machine: USHORT, attributes: *mut u32) -> HRESULT;
    }
    const USER_ENABLED: u32 = 1;
    let machine = match platform {
        PLATFORM_INTEL => IMAGE_FILE_MACHINE_I386,
        PLATFORM_X64 => IMAGE_FILE_MACHINE_AMD64,
        PLATFORM_ARM => IMAGE_FILE_MACHINE_ARMNT,
        PLATFORM_ARM64 => IMAGE_FILE_MACHINE_ARM64,
        _ => return false, // Itanium
    };
    let mut attributes = 0;
    GetMachineTypeAttributes(machine as USHORT, &mut attributes) >= 0
        && attributes & USER_ENABLED != 0
}

unsafe extern "C" fn validate_package(package: *mut MSIPACKAGE) -> UINT {
    let mut i: UINT;

    if !validate_package_platform((*package).platform) {
        return ERROR_INSTALL_PLATFORM_UNSUPPORTED;
    }

    if (*package).platform == PLATFORM_X64 && (*package).version < 200 {
        return ERROR_INSTALL_PACKAGE_INVALID;
    }

    if (*package).num_langids == 0 {
        return ERROR_SUCCESS;
    }
    i = 0;
    while i < (*package).num_langids {
        let mut langid: LANGID = *(*package).langids.offset(i as isize);

        if PRIMARYLANGID!(langid) == (LANG_NEUTRAL as u16) {
            langid = MAKELANGID!(PRIMARYLANGID!(GetSystemDefaultLangID()), SUBLANGID!(langid));
        }
        if SUBLANGID!(langid) == (SUBLANG_NEUTRAL as u16) {
            langid = MAKELANGID!(PRIMARYLANGID!(langid), SUBLANGID!(GetSystemDefaultLangID()));
        }
        if IsValidLocale((langid) as LCID, LCID_INSTALLED) != 0 {
            return ERROR_SUCCESS;
        }
        i = i.wrapping_add(1);
    }
    return ERROR_INSTALL_LANGUAGE_UNSUPPORTED;
}

unsafe extern "C" fn get_property(db: *mut MSIDATABASE, prop: *const WCHAR) -> *mut WCHAR {
    let mut query: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut ret: *mut WCHAR = core::ptr::null_mut();

    swprintf(query.as_mut_ptr(), (ARRAY_SIZE!(query)) as _, RUSTCONV_WSTR_6DB510D40DE8.as_ptr(), prop);
    if MSI_DatabaseOpenViewW(db, query.as_mut_ptr(), core::ptr::addr_of_mut!(view)) != ERROR_SUCCESS
    {
        return core::ptr::null_mut();
    }
    if MSI_ViewExecute(view, core::ptr::null_mut()) != ERROR_SUCCESS
    {
        MSI_ViewClose(view);
        msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
        return core::ptr::null_mut();
    }
    if MSI_ViewFetch(view, core::ptr::addr_of_mut!(rec)) == ERROR_SUCCESS
    {
        ret = wcsdup(
            MSI_RecordGetString(rec, 1) as *const WCHAR,
        ) as *mut WCHAR;
        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    }
    MSI_ViewClose(view);
    msiobj_release(core::ptr::addr_of_mut!((*view).hdr));
    return ret;
}

unsafe extern "C" fn get_product_code(db: *mut MSIDATABASE) -> *mut WCHAR {
    return get_property(db, RUSTCONV_WSTR_7C445E840EBC.as_ptr() as *const WCHAR as *const u16) as *mut WCHAR;
}

unsafe extern "C" fn get_registered_local_package(
    product: *const WCHAR,
    localfile: *mut WCHAR,
) -> UINT {
    let mut context: MSIINSTALLCONTEXT = 0;
    let mut filename: *mut WCHAR = core::ptr::null_mut();
    let mut props_key: HKEY = core::ptr::null_mut();
    let mut r: UINT;

    r = msi_locate_product(product, core::ptr::addr_of_mut!(context));
    if r != ERROR_SUCCESS {
        return r;
    }

    r = MSIREG_OpenInstallProps(
        product,
        context,
        core::ptr::null(),
        core::ptr::addr_of_mut!(props_key),
        (FALSE) as BOOL,
    );
    if r != ERROR_SUCCESS {
        return r;
    }

    filename = msi_reg_get_val_str(props_key, (INSTALLPROPERTY_LOCALPACKAGEW).as_ptr());
    RegCloseKey(props_key);
    if filename.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    lstrcpyW(localfile, filename);
    free((filename).cast());
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_package_code(db: *mut MSIDATABASE) -> *mut WCHAR {
    let mut ret: *mut WCHAR;
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut();
    let mut r: UINT;

    r = msi_get_suminfo((*db).storage, 0 as UINT, core::ptr::addr_of_mut!(si));
    if r != ERROR_SUCCESS as UINT {
        r = msi_get_db_suminfo(db, 0 as UINT, core::ptr::addr_of_mut!(si));
        if r != ERROR_SUCCESS as UINT {
            WARN!("failed to load summary info %u\n", r);
            return core::ptr::null_mut();
        }
    }
    ret = msi_suminfo_dup_string(si, PID_REVNUMBER as UINT);
    msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
    return ret;
}

unsafe extern "C" fn get_local_package(db: *mut MSIDATABASE, localfile: *mut WCHAR) -> UINT {
    let mut product_code: *mut WCHAR = core::ptr::null_mut();
    let mut r: UINT = 0;
    product_code = get_product_code(db);
    if product_code.is_null() {
        return ERROR_INSTALL_PACKAGE_INVALID as UINT;
    }
    r = get_registered_local_package(product_code, localfile);
    free(product_code as *mut core::ffi::c_void);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn msi_set_original_database_property(db: *mut MSIDATABASE, package: *const WCHAR) -> UINT {
    let mut r: UINT = 0;
    if UrlIsW(package as LPCWSTR, URLIS_URL) != 0 {
        r = msi_set_property(db, RUSTCONV_WSTR_F3D9C0C4B625.as_ptr(), package, -(1 as core::ffi::c_int));
    } else if *package.offset(0 as isize) as core::ffi::c_int == '#' as core::ffi::c_int {
        r = msi_set_property(db, RUSTCONV_WSTR_F3D9C0C4B625.as_ptr(), (*db).path as *const WCHAR, -(1 as core::ffi::c_int));
    } else {
        let mut len: DWORD = 0;
        let mut path: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        len = GetFullPathNameW(package as LPCWSTR, 0, core::ptr::null_mut::<WCHAR>(), core::ptr::null_mut::<LPWSTR>());
        if len == 0 {
            return GetLastError() as UINT;
        }
        path = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
        if path.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
        len = GetFullPathNameW(package as LPCWSTR, len, path as LPWSTR, core::ptr::null_mut::<LPWSTR>());
        r = msi_set_property(db, RUSTCONV_WSTR_F3D9C0C4B625.as_ptr(), path, len as core::ffi::c_int);
        free(path as *mut core::ffi::c_void);
    }
    return r;
}

unsafe extern "C" fn AppHelpCheckPackage(szPackage: LPCWSTR) {
    let mut ExeType: USHORT = 0;
    let mut Reason: ULONG = 0;

    let mut QueryResult: PVOID = core::ptr::null_mut();
    let mut QueryResultSize: ULONG = 0;

    let mut Handle: HANDLE = core::ptr::null_mut();
    let Continue: BOOL = ApphelpCheckRunAppEx(
        Handle,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        szPackage as PCWSTR,
        core::ptr::null_mut(),
        ExeType,
        core::ptr::addr_of_mut!(Reason),
        core::ptr::addr_of_mut!(QueryResult),
        core::ptr::addr_of_mut!(QueryResultSize),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );

    if Continue != 0 {
        if (Reason & (APPHELP_VALID_RESULT | APPHELP_RESULT_FOUND))
            == (APPHELP_VALID_RESULT | APPHELP_RESULT_FOUND)
        {
            let mut dwToken: DWORD = 0;
            let hsdb: PVOID = SdbInitDatabase(
                HID_DOS_PATHS | SDB_DATABASE_MAIN_SHIM,
                core::ptr::null(),
            );
            if !hsdb.is_null() {
                let bShim: BOOL = SE_DynamicShim(
                    szPackage,
                    hsdb,
                    QueryResult,
                    b"msi.dll\0".as_ptr() as LPCSTR,
                    core::ptr::addr_of_mut!(dwToken),
                );
                ERR!("ReactOS HACK(CORE-13283): Used SE_DynamicShim %d!\n", bShim);

                SdbReleaseDatabase(hsdb);
            } else {
                ERR!("Unable to open SDB_DATABASE_MAIN_SHIM\n");
            }
        }
    }

    if !QueryResult.is_null() {
        RtlFreeHeap(RtlGetProcessHeap!(), 0, QueryResult);
    }
}
#[no_mangle]
pub unsafe extern "C" fn MSI_OpenPackageW(szPackage: LPCWSTR, dwOptions: DWORD, pPackage: *mut *mut MSIPACKAGE) -> UINT {
    let mut db: *mut MSIDATABASE = core::ptr::null_mut();
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut handle: MSIHANDLE = 0;
    let mut data_row: *mut MSIRECORD = core::ptr::null_mut();
    let mut info_row: *mut MSIRECORD = core::ptr::null_mut();
    let mut r: UINT = 0;
    let mut localfile: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut cachefile: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut file: LPCWSTR = szPackage;
    let mut index: DWORD = 0;
    let mut si: *mut MSISUMMARYINFO = core::ptr::null_mut();
    let mut delete_on_close: BOOL = (FALSE) as BOOL;
    let mut info_template: *mut WCHAR = core::ptr::null_mut();
    let mut productname: *mut WCHAR = core::ptr::null_mut();
    let mut product_code: *mut WCHAR = core::ptr::null_mut();
    let mut context: MSIINSTALLCONTEXT = core::mem::zeroed::<MSIINSTALLCONTEXT>();

    MSI_ProcessMessage(core::ptr::null_mut::<MSIPACKAGE>(), INSTALLMESSAGE_INITIALIZE as INSTALLMESSAGE, 0 as *mut MSIRECORD);

    localfile[0 as usize] = 0 as WCHAR;
    if *szPackage.offset(0 as isize) == '#' as WCHAR {
        handle = wcstol(szPackage.offset(1 as isize) as *const WCHAR, core::ptr::null_mut::<*mut WCHAR>(), 10 as i32) as MSIHANDLE;
        db = msihandle2msiinfo(handle, MSIHANDLETYPE_DATABASE as UINT) as *mut MSIDATABASE;
        if db.is_null() {
            return ERROR_INVALID_HANDLE as UINT;
        }
    } else {
        // The cached copy must be the same PACKAGE, not merely the same product version:
        // a rebuilt package of one version was run from the stale cache (Wine 16a2532a).
        let mut package_code: *mut WCHAR = core::ptr::null_mut();

        if UrlIsW(szPackage, URLIS_URL) != 0 {
            r = msi_download_file(szPackage, core::ptr::addr_of_mut!(cachefile) as *mut WCHAR as LPWSTR);
            if r != ERROR_SUCCESS as UINT {
                return r;
            }

            file = core::ptr::addr_of_mut!(cachefile) as *mut WCHAR as LPCWSTR;
        }
        AppHelpCheckPackage(file);

        r = MSI_OpenDatabaseW(file, MSIDBOPEN_READONLY, core::ptr::addr_of_mut!(db));
        if r != ERROR_SUCCESS as UINT {
            if GetFileAttributesW(file) == INVALID_FILE_ATTRIBUTES as DWORD {
                return ERROR_FILE_NOT_FOUND as UINT;
            }
            return r;
        }
        r = get_local_package(db, core::ptr::addr_of_mut!(localfile) as *mut WCHAR);
        if r != ERROR_SUCCESS as UINT || GetFileAttributesW(core::ptr::addr_of_mut!(localfile) as *mut WCHAR as LPCWSTR) == INVALID_FILE_ATTRIBUTES as DWORD {
            let mut localfile_attr: DWORD = 0;

            r = msi_create_empty_local_file(core::ptr::addr_of_mut!(localfile) as *mut WCHAR as LPWSTR, RUSTCONV_WSTR_1AA03B0B214A.as_ptr());
            if r != ERROR_SUCCESS as UINT {
                msiobj_release(core::ptr::addr_of_mut!((*db).hdr));
                return r;
            }

            if CopyFileW(file, core::ptr::addr_of_mut!(localfile) as *mut WCHAR as LPCWSTR, (FALSE) as BOOL) == 0 {
                r = GetLastError() as UINT;
                WARN!(b"unable to copy package %s to %s (%u)\n\0".as_ptr() as *const i8, debugstr_w(file), debugstr_w(core::ptr::addr_of_mut!(localfile) as *mut WCHAR as LPCWSTR), r);
                DeleteFileW(core::ptr::addr_of_mut!(localfile) as *mut WCHAR as LPCWSTR);
                msiobj_release(core::ptr::addr_of_mut!((*db).hdr));
                return r;
            }
            delete_on_close = (TRUE) as BOOL;

            /* Remove read-only bit, we are opening it with write access in MSI_OpenDatabaseW below. */
            localfile_attr = GetFileAttributesW(core::ptr::addr_of_mut!(localfile) as *mut WCHAR as LPCWSTR);
            if (localfile_attr & (FILE_ATTRIBUTE_READONLY as DWORD)) != 0 {
                SetFileAttributesW(core::ptr::addr_of_mut!(localfile) as *mut WCHAR as LPCWSTR, localfile_attr & !(FILE_ATTRIBUTE_READONLY as DWORD));
            }
        } else if (dwOptions & (WINE_OPENPACKAGEFLAGS_RECACHE as DWORD)) != 0 {
            if CopyFileW(file, core::ptr::addr_of_mut!(localfile) as *mut WCHAR as LPCWSTR, (FALSE) as BOOL) == 0 {
                r = GetLastError() as UINT;
                WARN!(b"unable to update cached package (%u)\n\0".as_ptr() as *const i8, r);
                msiobj_release(core::ptr::addr_of_mut!((*db).hdr));
                return r;
            }
        } else {
            package_code = msi_get_package_code(db);
        }
        msiobj_release(core::ptr::addr_of_mut!((*db).hdr));

        r = MSI_OpenDatabaseW(core::ptr::addr_of_mut!(localfile) as *mut WCHAR as LPCWSTR, MSIDBOPEN_TRANSACT, core::ptr::addr_of_mut!(db));
        if r != ERROR_SUCCESS as UINT {
            free(package_code as *mut core::ffi::c_void);
            return r;
        }

        if !package_code.is_null() {
            let cache_code: *mut WCHAR = msi_get_package_code(db);
            if cache_code.is_null() || wcsicmp(package_code, cache_code) != 0 {
                msiobj_release(core::ptr::addr_of_mut!((*db).hdr));
                free(package_code as *mut core::ffi::c_void);
                free(cache_code as *mut core::ffi::c_void);
                return ERROR_PRODUCT_VERSION as UINT;
            }
            free(package_code as *mut core::ffi::c_void);
            free(cache_code as *mut core::ffi::c_void);
        }
    }
    package = MSI_CreatePackage(db);
    msiobj_release(core::ptr::addr_of_mut!((*db).hdr));
    if package.is_null() {
        return ERROR_INSTALL_PACKAGE_INVALID as UINT;
    }
    (*package).localfile = wcsdup(core::ptr::addr_of_mut!(localfile) as *mut WCHAR) as LPWSTR;
    (*package).delete_on_close = delete_on_close;

    r = msi_get_suminfo((*db).storage, 0 as UINT, core::ptr::addr_of_mut!(si));
    if r != ERROR_SUCCESS as UINT {
        r = msi_get_db_suminfo(db, 0 as UINT, core::ptr::addr_of_mut!(si));
        if r != ERROR_SUCCESS as UINT {
            WARN!(b"failed to load summary info\n\0".as_ptr() as *const i8);
            msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
            return ERROR_INSTALL_PACKAGE_INVALID as UINT;
        }
    }
    r = parse_suminfo(si, package);
    msiobj_release(core::ptr::addr_of_mut!((*si).hdr));
    if r != ERROR_SUCCESS as UINT {
        WARN!(b"failed to parse summary info %u\n\0".as_ptr() as *const i8, r);
        msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
        return r;
    }
    r = validate_package(package);
    if r != ERROR_SUCCESS as UINT {
        msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
        return r;
    }
    msi_set_property((*package).db, RUSTCONV_WSTR_04152469CE43.as_ptr(), (*db).path, -(1 as i32));
    set_installed_prop(package);
    msi_set_context(package);

    product_code = get_product_code(db);
    if msi_locate_product(product_code as LPCWSTR, core::ptr::addr_of_mut!(context)) == ERROR_SUCCESS as UINT {
        msi_set_property((*package).db, RUSTCONV_WSTR_1869A9E97FFE.as_ptr(), RUSTCONV_WSTR_60864AAE2645.as_ptr(), -(1 as i32));
    }
    free(product_code as *mut core::ffi::c_void);

    while (1) != 0 {
        let mut patch_code: [WCHAR; (GUID_SIZE as _)] = [0; (GUID_SIZE as _)];
        r = MsiEnumPatchesExW(
            (*package).ProductCode as LPCWSTR,
            core::ptr::null::<WCHAR>(),
            (*package).Context as DWORD,
            MSIPATCHSTATE_APPLIED as DWORD,
            index,
            core::ptr::addr_of_mut!(patch_code) as *mut WCHAR as LPWSTR,
            core::ptr::null_mut::<WCHAR>(),
            core::ptr::null_mut::<MSIINSTALLCONTEXT>(),
            core::ptr::null_mut::<WCHAR>(),
            core::ptr::null_mut::<DWORD>(),
        );
        if r != ERROR_SUCCESS as UINT {
            break;
        }

        r = msi_apply_registered_patch(package, core::ptr::addr_of_mut!(patch_code) as *mut WCHAR as LPCWSTR);
        if r != ERROR_SUCCESS as UINT {
            ERR!(b"registered patch failed to apply %u\n\0".as_ptr() as *const i8, r);
            msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
            return r;
        }
        index = index.wrapping_add(1);
    }
    if index != 0 {
        msi_adjust_privilege_properties(package);
    }

    r = msi_set_original_database_property((*package).db, szPackage);
    if r != ERROR_SUCCESS as UINT {
        msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
        return r;
    }
    if !gszLogFile.is_null() {
        (*package).log_file = CreateFileW(
            gszLogFile as LPCWSTR,
            GENERIC_WRITE as DWORD,
            FILE_SHARE_WRITE as DWORD,
            core::ptr::null_mut(),
            OPEN_EXISTING as DWORD,
            FILE_ATTRIBUTE_NORMAL as DWORD,
            core::ptr::null_mut(),
        );
    }

    data_row = MSI_CreateRecord(3 as UINT);
    if data_row.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }
    MSI_RecordSetStringW(data_row, 0 as UINT, core::ptr::null::<WCHAR>());
    MSI_RecordSetInteger(data_row, 1 as UINT, 0 as i32);
    MSI_RecordSetInteger(
        data_row,
        2 as UINT,
        if (*package).num_langids != 0 {
            *(*package).langids.offset(0 as isize) as i32
        } else {
            0 as i32
        },
    );
    MSI_RecordSetInteger(
        data_row,
        3 as UINT,
        msi_get_string_table_codepage((*(*package).db).strings as *const _) as i32,
    );
    MSI_ProcessMessageVerbatim(package, INSTALLMESSAGE_COMMONDATA as INSTALLMESSAGE, data_row);

    info_row = MSI_CreateRecord(0 as UINT);
    if info_row.is_null() {
        msiobj_release(core::ptr::addr_of_mut!((*data_row).hdr));
        return ERROR_OUTOFMEMORY as UINT;
    }
    info_template = msi_get_error_message((*package).db, (MSIERR_INFO_LOGGINGSTART as UINT) as i32);
    MSI_RecordSetStringW(info_row, 0 as UINT, info_template as LPCWSTR);
    free(info_template as *mut core::ffi::c_void);
    MSI_ProcessMessage(
        package,
        (INSTALLMESSAGE_INFO as i32 | MB_ICONHAND as i32) as INSTALLMESSAGE,
        info_row,
    );

    MSI_ProcessMessage(package, INSTALLMESSAGE_COMMONDATA as INSTALLMESSAGE, data_row);

    productname = msi_dup_property((*package).db, (INSTALLPROPERTY_PRODUCTNAMEW).as_ptr());
    MSI_RecordSetInteger(data_row, 1 as UINT, 1 as i32);
    MSI_RecordSetStringW(data_row, 2 as UINT, productname as LPCWSTR);
    MSI_RecordSetStringW(data_row, 3 as UINT, core::ptr::null::<WCHAR>());
    MSI_ProcessMessage(package, INSTALLMESSAGE_COMMONDATA as INSTALLMESSAGE, data_row);

    free(productname as *mut core::ffi::c_void);
    msiobj_release(core::ptr::addr_of_mut!((*info_row).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*data_row).hdr));

    *pPackage = package;
    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiOpenPackageExW(
    szPackage: *const WCHAR,
    dwOptions: DWORD,
    phPackage: *mut MSIHANDLE,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut ret: UINT = 0;

    if szPackage.is_null() || phPackage.is_null() {
        return ERROR_INVALID_PARAMETER;
    }

    if *szPackage == 0 {
        return ERROR_FUNCTION_FAILED;
    }

    if dwOptions != 0 {
        FIXME!("dwOptions %#lx not supported\n", dwOptions);
    }

    ret = MSI_OpenPackageW(szPackage, 0, &raw mut package);
    if ret == ERROR_SUCCESS {
        *phPackage = alloc_msihandle(core::ptr::addr_of_mut!((*package).hdr));
        if *phPackage == 0 {
            ret = ERROR_NOT_ENOUGH_MEMORY;
        }
        msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    } else {
        MSI_ProcessMessage(core::ptr::null_mut(), INSTALLMESSAGE_TERMINATE, core::ptr::null_mut());
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiOpenPackageW(szPackage: LPCWSTR, phPackage: *mut MSIHANDLE) -> UINT {
    return MsiOpenPackageExW(szPackage, 0, phPackage);
}

#[no_mangle]
pub unsafe extern "system" fn MsiOpenPackageExA(
    szPackage: LPCSTR,
    dwOptions: DWORD,
    phPackage: *mut MSIHANDLE,
) -> UINT {
    let mut szwPack: LPWSTR = core::ptr::null_mut();
    let mut ret: UINT;

    if !szPackage.is_null() {
        szwPack = strdupAtoW(szPackage);
        if szwPack.is_null() {
            return ERROR_OUTOFMEMORY;
        }
    }

    ret = MsiOpenPackageExW(szwPack as *const WCHAR, dwOptions, phPackage);

    free(szwPack as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiOpenPackageA(szPackage: LPCSTR, phPackage: *mut MSIHANDLE) -> UINT {
    return MsiOpenPackageExA(szPackage, 0, phPackage);
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetActiveDatabase(hInstall: MSIHANDLE) -> MSIHANDLE {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut::<MSIPACKAGE>();
    let mut handle: MSIHANDLE = 0;
    let mut remote: MSIHANDLE = 0;

    TRACE!("%lu\n", hInstall);
    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE) as *mut MSIPACKAGE;
    if !package.is_null() {
        handle = alloc_msihandle(&raw mut (*(*package).db).hdr);
        msiobj_release(&raw mut (*package).hdr);
    } else {
        remote = msi_get_remote(hInstall);
        if remote != 0 {
            if remote_GetActiveDatabase_guarded(
                Some(rpc_filter),
                core::ptr::null_mut::<DWORD>(),
                &raw mut handle,
                remote,
            ) != 0
            {
                handle = alloc_msi_remote_handle(handle);
            } else {
                handle = 0;
            }
        }
    }

    return handle;
}

unsafe extern "C" fn internal_ui_handler(
    mut package: *mut MSIPACKAGE,
    mut eMessageType: INSTALLMESSAGE,
    mut record: *mut MSIRECORD,
    mut message: LPCWSTR,
) -> INT {
    if package.is_null()
        || ((*package).ui_level as ::core::ffi::c_uint & INSTALLUILEVEL_MASK as ::core::ffi::c_uint)
            == INSTALLUILEVEL_NONE as ::core::ffi::c_uint
    {
        return 0 as INT;
    }

    /* todo: check if message needs additional styles (topmost/foreground/modality?) */

    match (eMessageType as ::core::ffi::c_uint) & 0xff000000 as ::core::ffi::c_uint {
        INSTALLMESSAGE_FATALEXIT | INSTALLMESSAGE_ERROR | INSTALLMESSAGE_OUTOFDISKSPACE => {
            if (*package).ui_level as ::core::ffi::c_uint & INSTALLUILEVEL_PROGRESSONLY as ::core::ffi::c_uint != 0 {
                return 0 as INT;
            }
            if (eMessageType as ::core::ffi::c_uint) & MB_ICONMASK as ::core::ffi::c_uint == 0 {
                eMessageType = ::core::mem::transmute::<::core::ffi::c_uint, INSTALLMESSAGE>(
                    eMessageType as ::core::ffi::c_uint | MB_ICONEXCLAMATION as ::core::ffi::c_uint,
                );
            }
            return MessageBoxW(
                gUIhwnd,
                message,
                RUSTCONV_WSTR_9CBA738E73EB.as_ptr(),
                (eMessageType as UINT) & 0x00ffffff as UINT,
            ) as INT;
        }
        INSTALLMESSAGE_WARNING => {
            if (*package).ui_level as ::core::ffi::c_uint & INSTALLUILEVEL_PROGRESSONLY as ::core::ffi::c_uint != 0 {
                return 0 as INT;
            }
            if (eMessageType as ::core::ffi::c_uint) & MB_ICONMASK as ::core::ffi::c_uint == 0 {
                eMessageType = ::core::mem::transmute::<::core::ffi::c_uint, INSTALLMESSAGE>(
                    eMessageType as ::core::ffi::c_uint | MB_ICONASTERISK as ::core::ffi::c_uint,
                );
            }
            return MessageBoxW(
                gUIhwnd,
                message,
                RUSTCONV_WSTR_9CBA738E73EB.as_ptr(),
                (eMessageType as UINT) & 0x00ffffff as UINT,
            ) as INT;
        }
        INSTALLMESSAGE_USER => {
            if (*package).ui_level as ::core::ffi::c_uint & INSTALLUILEVEL_PROGRESSONLY as ::core::ffi::c_uint != 0 {
                return 0 as INT;
            }
            if (eMessageType as ::core::ffi::c_uint) & MB_ICONMASK as ::core::ffi::c_uint == 0 {
                eMessageType = ::core::mem::transmute::<::core::ffi::c_uint, INSTALLMESSAGE>(
                    eMessageType as ::core::ffi::c_uint | MB_USERICON as ::core::ffi::c_uint,
                );
            }
            return MessageBoxW(
                gUIhwnd,
                message,
                RUSTCONV_WSTR_9CBA738E73EB.as_ptr(),
                (eMessageType as UINT) & 0x00ffffff as UINT,
            ) as INT;
        }
        INSTALLMESSAGE_INFO | INSTALLMESSAGE_INITIALIZE | INSTALLMESSAGE_TERMINATE | INSTALLMESSAGE_INSTALLSTART | INSTALLMESSAGE_INSTALLEND => {
            return 0 as INT;
        }
        INSTALLMESSAGE_SHOWDIALOG => {
            let mut dialog: LPWSTR = msi_dup_record_field(record, 0) as LPWSTR;
            let mut rc: INT = ACTION_DialogBox(package, dialog as LPCWSTR);
            free(dialog as *mut ::core::ffi::c_void);
            return rc;
        }
        INSTALLMESSAGE_ACTIONSTART => {
            let mut deformatted: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
            let mut uirow: *mut MSIRECORD = MSI_CreateRecord(1 as UINT);
            if uirow.is_null() {
                return -(1 as INT);
            }
            deformat_string(
                package,
                MSI_RecordGetString(record, 2 as UINT) as LPCWSTR,
                &raw mut deformatted,
            );
            MSI_RecordSetStringW(uirow, 1 as UINT, deformatted as LPCWSTR);
            msi_event_fire(package, RUSTCONV_WSTR_B7468C4C7F43.as_ptr(), uirow);

            free(deformatted as *mut ::core::ffi::c_void);
            msiobj_release(&raw mut (*uirow).hdr);
            return 1 as INT;
        }
        INSTALLMESSAGE_ACTIONDATA => {
            let mut uirow: *mut MSIRECORD = MSI_CreateRecord(1 as UINT);
            if uirow.is_null() {
                return -(1 as INT);
            }
            MSI_RecordSetStringW(uirow, 1 as UINT, message);
            msi_event_fire(package, RUSTCONV_WSTR_1E11A117FA32.as_ptr(), uirow);
            msiobj_release(&raw mut (*uirow).hdr);

            if (*package).action_progress_increment != 0 {
                uirow = MSI_CreateRecord(2 as UINT);
                if uirow.is_null() {
                    return -(1 as INT);
                }
                MSI_RecordSetInteger(uirow, 1 as UINT, 2 as ::core::ffi::c_int);
                MSI_RecordSetInteger(
                    uirow,
                    2 as UINT,
                    (*package).action_progress_increment as ::core::ffi::c_int,
                );
                msi_event_fire(package, RUSTCONV_WSTR_0758A1C76ED5.as_ptr(), uirow);
                msiobj_release(&raw mut (*uirow).hdr);
            }
            return 1 as INT;
        }
        INSTALLMESSAGE_PROGRESS => {
            msi_event_fire(package, RUSTCONV_WSTR_0758A1C76ED5.as_ptr(), record);
            return 1 as INT;
        }
        INSTALLMESSAGE_COMMONDATA => {
            match MSI_RecordGetInteger(record, 1 as UINT) {
                0 | 1 => {
                    /* do nothing */
                    return 0 as INT;
                }
                _ => {
                    /* fall through */
                }
            }
        }
        _ => {}
    }
    /* default: */
    WINE_FIXME!("internal UI not implemented for message 0x%08x (UI level = %x)\n", eMessageType as ::core::ffi::c_uint, (*package).ui_level as ::core::ffi::c_uint);
    return 0 as INT;
}

unsafe extern "C" fn get_internal_error_message(error: ::core::ffi::c_int) -> LPCWSTR {
    let mut i: ::core::ffi::c_int = 0;
    while internal_errors[i as usize].id != 0 {
        if internal_errors[i as usize].id == error {
            return internal_errors[i as usize].text as LPCWSTR;
        }
        i += 1;
    }
    FIXME!("missing error message %d\n", error);
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_error_message(db: *mut MSIDATABASE, error: i32) -> LPWSTR {
    let mut record: *mut MSIRECORD = core::ptr::null_mut();
    let mut ret: LPWSTR = core::ptr::null_mut();

    record = MSI_QueryGetRecord(db, RUSTCONV_WSTR_C706467B9100.as_ptr(), error);
    if !record.is_null() {
        ret = msi_dup_record_field(record, 1) as LPWSTR;
        msiobj_release(core::ptr::addr_of_mut!((*record).hdr));
    } else if error < 2000 {
        let mut len: i32 = LoadStringW(
            msi_hInstance,
            (IDS_ERROR_BASE + (error) as u32) as u32,
            core::ptr::addr_of_mut!(ret) as LPWSTR,
            0,
        );
        if len != 0 {
            ret = malloc(
                ((len + 1) as usize) * core::mem::size_of::<WCHAR>(),
            ) as LPWSTR;
            LoadStringW(
                msi_hInstance,
                (IDS_ERROR_BASE + (error) as u32) as u32,
                ret,
                len + 1,
            );
        } else {
            ret = core::ptr::null_mut();
        }
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_ProcessMessageVerbatim(
    package: *mut MSIPACKAGE,
    eMessageType: INSTALLMESSAGE,
    record: *mut MSIRECORD,
) -> INT {
    let mut message: LPWSTR = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut log_type: DWORD = (1 as DWORD) << ((eMessageType as DWORD) >> (24 as DWORD));
    let mut res: UINT = 0;
    let mut rc: INT = 0 as INT;
    let mut msg: *mut i8 = core::ptr::null_mut();

    if ((TRACE_ON!(__wine_dbch_msi)) != 0) {
        dump_record(record);
    }

    if package.is_null() || record.is_null() {
        message = core::ptr::null_mut();
    } else {
        res = MSI_FormatRecordW(package, record, message, core::ptr::addr_of_mut!(len));
        if res != (ERROR_SUCCESS as UINT) && res != (ERROR_MORE_DATA as UINT) {
            return res as INT;
        }
        len = len.wrapping_add(1);
        message = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as LPWSTR;
        if message.is_null() {
            return ERROR_OUTOFMEMORY as INT;
        }
        MSI_FormatRecordW(package, record, message, core::ptr::addr_of_mut!(len));
    }

    /* convert it to ANSI */
    len = WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        message as LPCWSTR,
        -(1 as INT),
        core::ptr::null_mut(),
        0 as INT,
        core::ptr::null(),
        core::ptr::null_mut(),
    ) as DWORD;
    msg = malloc(len as usize) as *mut i8;
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        message as LPCWSTR,
        -(1 as INT),
        msg as LPSTR,
        len as INT,
        core::ptr::null(),
        core::ptr::null_mut(),
    );

    if gUIHandlerRecord.is_some() && (gUIFilterRecord & log_type) != 0 {
        let mut rec: MSIHANDLE = alloc_msihandle(core::ptr::addr_of_mut!((*record).hdr));
        rc = gUIHandlerRecord.unwrap_unchecked()(
            gUIContextRecord,
            eMessageType as UINT,
            rec,
        );
        MsiCloseHandle(rec);
    }
    if rc == 0 && gUIHandlerW.is_some() && (gUIFilter & log_type) != 0 {
        rc = gUIHandlerW.unwrap_unchecked()(
            gUIContext,
            eMessageType as UINT,
            message as LPCWSTR,
        );
    } else if rc == 0 && gUIHandlerA.is_some() && (gUIFilter & log_type) != 0 {
        rc = gUIHandlerA.unwrap_unchecked()(
            gUIContext,
            eMessageType as UINT,
            msg as LPCSTR,
        );
    }

    if rc == 0 {
        rc = internal_ui_handler(package, eMessageType, record, message as LPCWSTR);
    }

    if rc == 0
        && !package.is_null()
        && (*package).log_file != (INVALID_HANDLE_VALUE) as HANDLE
        && ((eMessageType as DWORD) & (0xff000000 as DWORD)) != (INSTALLMESSAGE_PROGRESS as DWORD)
    {
        let mut written: DWORD = 0;
        WriteFile(
            (*package).log_file,
            msg as LPCVOID,
            len.wrapping_sub(1 as DWORD),
            core::ptr::addr_of_mut!(written),
            core::ptr::null_mut(),
        );
        WriteFile(
            (*package).log_file,
            b"\n\0".as_ptr() as *const i8 as LPCVOID,
            1 as DWORD,
            core::ptr::addr_of_mut!(written),
            core::ptr::null_mut(),
        );
    }
    free(msg as *mut core::ffi::c_void);
    free(message as *mut core::ffi::c_void);

    rc
}
#[no_mangle]
pub unsafe extern "C" fn MSI_ProcessMessage(package: *mut MSIPACKAGE, eMessageType: INSTALLMESSAGE, record: *mut MSIRECORD) -> INT {
    match (eMessageType as u32) & 0xff000000 {
        INSTALLMESSAGE_FATALEXIT | INSTALLMESSAGE_ERROR | INSTALLMESSAGE_WARNING | INSTALLMESSAGE_USER | INSTALLMESSAGE_INFO | INSTALLMESSAGE_OUTOFDISKSPACE => {
            if (MSI_RecordGetInteger(record, 1)) as u32 != MSI_NULL_INTEGER {
                /* error message */

                let mut template: LPWSTR = core::ptr::null_mut();
                let mut template_rec: LPWSTR = core::ptr::null_mut();
                let mut template_prefix: LPWSTR = core::ptr::null_mut();
                let error: i32 = MSI_RecordGetInteger(record, 1);

                if MSI_RecordIsNull(record, 0) != 0 {
                    if error >= 32 {
                        template_rec = msi_get_error_message((*package).db, error) as LPWSTR;

                        if template_rec.is_null() && error >= 2000 {
                            /* internal error, not localized */
                            template_rec = get_internal_error_message(error) as LPWSTR;
                            if !template_rec.is_null() {
                                MSI_RecordSetStringW(record, 0, template_rec);
                                MSI_ProcessMessageVerbatim(package, INSTALLMESSAGE_INFO, record);
                            }
                            template_rec = msi_get_error_message((*package).db, (MSIERR_INSTALLERROR as i32)) as LPWSTR;
                            MSI_RecordSetStringW(record, 0, template_rec);
                            MSI_ProcessMessageVerbatim(package, eMessageType, record);
                            free(template_rec as *mut core::ffi::c_void);
                            return 0;
                        }
                    }
                } else {
                    template_rec = msi_dup_record_field(record, 0) as LPWSTR;
                }

                template_prefix = msi_get_error_message((*package).db, ((eMessageType as u32) >> 24) as i32) as LPWSTR;
                if template_prefix.is_null() {
                    template_prefix = wcsdup(RUSTCONV_WSTR_96A296D224F2.as_ptr()) as LPWSTR;
                }

                if template_rec.is_null() {
                    /* always returns 0 */
                    MSI_RecordSetStringW(record, 0, template_prefix);
                    MSI_ProcessMessageVerbatim(package, eMessageType, record);
                    free(template_prefix as *mut core::ffi::c_void);
                    return 0;
                }

                template = malloc(
                    (wcslen(template_rec) as usize
                        + wcslen(template_prefix) as usize
                        + (1) as usize)
                        * core::mem::size_of::<WCHAR>(),
                ) as LPWSTR;
                if template.is_null() {
                    free(template_prefix as *mut core::ffi::c_void);
                    free(template_rec as *mut core::ffi::c_void);
                    return (ERROR_OUTOFMEMORY) as INT;
                }

                lstrcpyW(template, template_prefix);
                lstrcatW(template, template_rec);
                MSI_RecordSetStringW(record, 0, template);

                free(template_prefix as *mut core::ffi::c_void);
                free(template_rec as *mut core::ffi::c_void);
                free(template as *mut core::ffi::c_void);
            }
        }
        INSTALLMESSAGE_ACTIONSTART => {
            let template: *mut WCHAR = msi_get_error_message((*package).db, (MSIERR_ACTIONSTART as i32));
            MSI_RecordSetStringW(record, 0, template);
            free(template as *mut core::ffi::c_void);

            free((*package).LastAction as *mut core::ffi::c_void);
            free((*package).LastActionTemplate as *mut core::ffi::c_void);
            (*package).LastAction = msi_dup_record_field(record, 1) as LPWSTR;
            if (*package).LastAction.is_null() {
                (*package).LastAction = wcsdup(RUSTCONV_WSTR_96A296D224F2.as_ptr()) as LPWSTR;
            }
            (*package).LastActionTemplate = msi_dup_record_field(record, 3) as LPWSTR;
        }
        INSTALLMESSAGE_ACTIONDATA => {
            if !(*package).LastAction.is_null() && !(*package).LastActionTemplate.is_null() {
                let len: usize = (lstrlenW((*package).LastAction as LPCWSTR)
                    + lstrlenW((*package).LastActionTemplate as LPCWSTR)
                    + 7) as usize;
                let template: *mut WCHAR = malloc(len * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
                if template.is_null() {
                    return (ERROR_OUTOFMEMORY) as INT;
                }
                swprintf(
                    template as *mut wchar_t,
                    len,
                    RUSTCONV_WSTR_C6E5E1ABDA3F.as_ptr(),
                    (*package).LastAction,
                    (*package).LastActionTemplate,
                );
                MSI_RecordSetStringW(record, 0, template);
                free(template as *mut core::ffi::c_void);
            }
        }
        INSTALLMESSAGE_COMMONDATA => {
            let template: *mut WCHAR = msi_get_error_message((*package).db, (MSIERR_COMMONDATA as i32));
            MSI_RecordSetStringW(record, 0, template);
            free(template as *mut core::ffi::c_void);
        }
        _ => {}
    }

    return MSI_ProcessMessageVerbatim(package, eMessageType, record);
}

#[no_mangle]
pub unsafe extern "system" fn MsiProcessMessage(
    hInstall: MSIHANDLE,
    eMessageType: INSTALLMESSAGE,
    hRecord: MSIHANDLE,
) -> INT {
    let mut ret: UINT = ERROR_INVALID_HANDLE as UINT;
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut record: *mut MSIRECORD = core::ptr::null_mut();

    if (eMessageType as UINT & 0xff000000 as UINT) == INSTALLMESSAGE_INITIALIZE as UINT
        || (eMessageType as UINT & 0xff000000 as UINT) == INSTALLMESSAGE_TERMINATE as UINT
    {
        return -(1 as INT);
    }

    if (eMessageType as UINT & 0xff000000 as UINT) == INSTALLMESSAGE_COMMONDATA as UINT
        && MsiRecordGetInteger(hRecord, 1 as UINT) != 2 as INT
    {
        return -(1 as INT);
    }

    record = msihandle2msiinfo(hRecord, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if record.is_null() {
        return ERROR_INVALID_HANDLE as INT;
    }

    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE = 0;
        remote = msi_get_remote(hInstall);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as INT;
        }

        let mut code: DWORD = 0;
        let mut result: core::ffi::c_int = 0;
        if remote_ProcessMessage_guarded(
            Some(rpc_filter),
            core::ptr::addr_of_mut!(code),
            core::ptr::addr_of_mut!(result),
            remote,
            eMessageType,
            core::ptr::addr_of_mut!((*record).count) as *mut wire_record,
        ) != 0
        {
            ret = result as UINT;
        } else {
            ret = code as UINT;
        }

        msiobj_release(core::ptr::addr_of_mut!((*record).hdr));
        return ret as INT;
    }

    ret = MSI_ProcessMessage(package, eMessageType, record) as UINT;

    msiobj_release(core::ptr::addr_of_mut!((*record).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return ret as INT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetPropertyA(hInstall: MSIHANDLE, szName: LPCSTR, szValue: LPCSTR) -> UINT {
    let mut szwName: LPWSTR = core::ptr::null_mut();
    let mut szwValue: LPWSTR = core::ptr::null_mut();
    let mut r: UINT = ERROR_OUTOFMEMORY;

    'end: {
        szwName = strdupAtoW(szName);
        if !szName.is_null() && szwName.is_null() {
            break 'end;
        }

        szwValue = strdupAtoW(szValue);
        if !szValue.is_null() && szwValue.is_null() {
            break 'end;
        }

        r = MsiSetPropertyW(hInstall, szwName as LPCWSTR, szwValue as LPCWSTR);
    }

    free(szwName as *mut core::ffi::c_void);
    free(szwValue as *mut core::ffi::c_void);

    return r;
}
#[no_mangle]
pub unsafe extern "C" fn msi_reset_source_folders(package: *mut MSIPACKAGE) {
    let mut folder: *mut MSIFOLDER = core::ptr::null_mut();
    folder = ((*package).folders.next as *mut u8).offset(
        -(core::mem::offset_of!(MSIFOLDER, entry) as isize),
    ) as *mut MSIFOLDER;
    while core::ptr::addr_of_mut!((*folder).entry) != core::ptr::addr_of_mut!((*package).folders) {
        free((*folder).ResolvedSource as *mut core::ffi::c_void);
        (*folder).ResolvedSource = core::ptr::null_mut();
        folder = ((*folder).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(MSIFOLDER, entry) as isize),
        ) as *mut MSIFOLDER;
    }
}
#[no_mangle]
pub unsafe extern "C" fn msi_set_property(mut db: *mut MSIDATABASE, mut name: *const WCHAR, mut value: *const WCHAR, mut len: ::core::ffi::c_int) -> UINT {
    let mut view: *mut MSIQUERY = ::core::ptr::null_mut::<MSIQUERY>();
    let mut row: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();
    let mut sz: DWORD = 0;
    let mut query: [WCHAR; 1024] = [0; 1024];
    let mut rc: UINT = 0;
    WINE_TRACE!("%p %s %s %d\n", db, debugstr_w(name), debugstr_wn(value, len), len);
    if name.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    if *name.offset(0 as isize) == 0 {
        return (if !value.is_null() {
            ERROR_FUNCTION_FAILED
        } else {
            ERROR_SUCCESS
        }) as UINT;
    }
    if !value.is_null() && len < 0 {
        len = lstrlenW(value as LPCWSTR);
    }
    rc = msi_get_property(
        db,
        name as LPCWSTR,
        core::ptr::null_mut(),
        &raw mut sz,
    );
    if value.is_null() || (*value == 0 && len == 0) {
        swprintf(
            &raw mut query as *mut wchar_t,
            (ARRAY_SIZE!(query)) as _,
            RUSTCONV_WSTR_75AB4624151C.as_ptr(),
            name,
        );
    } else if rc == ERROR_MORE_DATA || rc == ERROR_SUCCESS {
        swprintf(
            &raw mut query as *mut wchar_t,
            (ARRAY_SIZE!(query)) as _,
            RUSTCONV_WSTR_51F5C23FE32F.as_ptr(),
            name,
        );
        row = MSI_CreateRecord(1);
        msi_record_set_string(row, 1, value, len);
    } else {
        lstrcpyW(
            &raw mut query as LPWSTR,
            RUSTCONV_WSTR_408B1D660964.as_ptr() as LPCWSTR,
        );
        row = MSI_CreateRecord(2);
        msi_record_set_string(row, 1, name, -1);
        msi_record_set_string(row, 2, value, len);
    }
    rc = MSI_DatabaseOpenViewW(db, &raw mut query as *mut WCHAR as LPCWSTR, &raw mut view);
    if rc == ERROR_SUCCESS {
        rc = MSI_ViewExecute(view, row);
        MSI_ViewClose(view);
        msiobj_release(&raw mut (*view).hdr);
    }
    if !row.is_null() {
        msiobj_release(&raw mut (*row).hdr);
    }
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn MsiSetPropertyW(hInstall: MSIHANDLE, szName: LPCWSTR, szValue: LPCWSTR) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut::<MSIPACKAGE>();
    let mut ret: UINT = 0;
    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut remote: MSIHANDLE = 0;
        remote = msi_get_remote(hInstall);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }
        let mut code: DWORD = 0;
        if remote_SetProperty_guarded(
            Some(rpc_filter),
            &raw mut code,
            &raw mut ret,
            remote,
            szName,
            szValue,
        ) == 0
        {
            ret = code as UINT;
        }
        return ret;
    }
    ret = msi_set_property(
        (*package).db,
        szName as *const WCHAR,
        szValue as *const WCHAR,
        -1,
    );
    if ret == ERROR_SUCCESS as UINT
        && wcscmp(szName, RUSTCONV_WSTR_1645A6D77C8B.as_ptr()) == 0
    {
        msi_reset_source_folders(package);
    }
    msiobj_release(&raw mut (*package).hdr);
    return ret;
}

unsafe extern "C" fn get_property_row(db: *mut MSIDATABASE, name: *const WCHAR) -> *mut MSIRECORD {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut row: *mut MSIRECORD = core::ptr::null_mut();
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut r: UINT;
    let mut buffer: *mut WCHAR;
    let mut length: core::ffi::c_int;

    if name.is_null() || *name == 0 {
        return core::ptr::null_mut();
    }

    if wcscmp(name, RUSTCONV_WSTR_49A34BB080EB.as_ptr()) == 0 {
        length = GetDateFormatW(
            LOCALE_USER_DEFAULT,
            DATE_SHORTDATE as DWORD,
            core::ptr::null::<SYSTEMTIME>(),
            core::ptr::null::<WCHAR>(),
            core::ptr::null_mut::<WCHAR>(),
            0,
        );
        if length == 0 {
            return core::ptr::null_mut();
        }
        buffer = malloc((length as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t))
            as *mut WCHAR;
        GetDateFormatW(
            LOCALE_USER_DEFAULT,
            DATE_SHORTDATE as DWORD,
            core::ptr::null::<SYSTEMTIME>(),
            core::ptr::null::<WCHAR>(),
            buffer as LPWSTR,
            length,
        );

        row = MSI_CreateRecord(1 as UINT);
        if row.is_null() {
            free(buffer as *mut core::ffi::c_void);
            return core::ptr::null_mut();
        }
        MSI_RecordSetStringW(row, 1 as UINT, buffer as LPCWSTR);
        free(buffer as *mut core::ffi::c_void);
        return row;
    } else if wcscmp(name, RUSTCONV_WSTR_BDBB73CDF3CE.as_ptr()) == 0 {
        length = GetTimeFormatW(
            LOCALE_USER_DEFAULT,
            TIME_NOTIMEMARKER as DWORD,
            core::ptr::null::<SYSTEMTIME>(),
            core::ptr::null::<WCHAR>(),
            core::ptr::null_mut::<WCHAR>(),
            0,
        );
        if length == 0 {
            return core::ptr::null_mut();
        }
        buffer = malloc((length as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t))
            as *mut WCHAR;
        GetTimeFormatW(
            LOCALE_USER_DEFAULT,
            TIME_NOTIMEMARKER as DWORD,
            core::ptr::null::<SYSTEMTIME>(),
            core::ptr::null::<WCHAR>(),
            buffer as LPWSTR,
            length,
        );

        row = MSI_CreateRecord(1 as UINT);
        if row.is_null() {
            free(buffer as *mut core::ffi::c_void);
            return core::ptr::null_mut();
        }
        MSI_RecordSetStringW(row, 1 as UINT, buffer as LPCWSTR);
        free(buffer as *mut core::ffi::c_void);
        return row;
    }

    rec = MSI_CreateRecord(1 as UINT);
    if rec.is_null() {
        return core::ptr::null_mut();
    }

    MSI_RecordSetStringW(rec, 1 as UINT, name as LPCWSTR);

    r = MSI_DatabaseOpenViewW(db, RUSTCONV_WSTR_3F189E85E00F.as_ptr() as LPCWSTR, &raw mut view);
    if r == ERROR_SUCCESS as UINT {
        MSI_ViewExecute(view, rec);
        MSI_ViewFetch(view, &raw mut row);
        MSI_ViewClose(view);
        msiobj_release(&raw mut (*view).hdr);
    }
    msiobj_release(&raw mut (*rec).hdr);
    return row;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_property(db: *mut MSIDATABASE, szName: LPCWSTR, szValueBuf: LPWSTR, pchValueBuf: LPDWORD) -> UINT {
    let mut row: *mut MSIRECORD;
    let mut rc: UINT = ERROR_FUNCTION_FAILED as UINT;

    row = get_property_row(db, szName as *const WCHAR);

    if *pchValueBuf > 0 as DWORD {
        *szValueBuf.offset(0 as isize) = 0 as WCHAR;
    }

    if !row.is_null() {
        rc = MSI_RecordGetStringW(row, 1 as UINT, szValueBuf, pchValueBuf);
        msiobj_release(core::ptr::addr_of_mut!((*row).hdr));
    }

    if rc == ERROR_SUCCESS as UINT {
        TRACE!("returning %s for property %s\n",
            debugstr_wn(szValueBuf as *const WCHAR, *pchValueBuf as core::ffi::c_int),
            debugstr_w(szName as *const WCHAR));
    } else if rc == ERROR_MORE_DATA as UINT {
        TRACE!("need %lu sized buffer for %s\n", *pchValueBuf,
            debugstr_w(szName as *const WCHAR));
    } else {
        *pchValueBuf = 0 as DWORD;
    }

    return rc;
}
#[no_mangle]
pub unsafe extern "C" fn msi_dup_property(db: *mut MSIDATABASE, prop: *const WCHAR) -> *mut WCHAR {
    let mut sz: DWORD = 0;
    let mut str: LPWSTR;
    let mut r: UINT;

    r = msi_get_property(db, prop, core::ptr::null_mut(), core::ptr::addr_of_mut!(sz));
    if r != ERROR_SUCCESS && r != ERROR_MORE_DATA {
        return core::ptr::null_mut();
    }

    sz = sz.wrapping_add(1);
    str = malloc((sz as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as LPWSTR;
    r = msi_get_property(db, prop, str, core::ptr::addr_of_mut!(sz));
    if r != ERROR_SUCCESS {
        free(str as *mut core::ffi::c_void);
        str = core::ptr::null_mut();
    }

    return str;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_property_int(mut db: *mut MSIDATABASE, mut prop: LPCWSTR, mut def: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut str: LPWSTR = msi_dup_property(db, prop) as LPWSTR;
    let mut val: i32 = if !str.is_null() {
        wcstol(str as *const WCHAR, core::ptr::null_mut(), 10) as i32
    } else {
        def
    };
    free(str as *mut core::ffi::c_void);
    return val;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetPropertyA(
    mut hinst: MSIHANDLE,
    mut name: *const ::core::ffi::c_char,
    mut buf: *mut ::core::ffi::c_char,
    mut sz: *mut DWORD,
) -> UINT {
    let mut value: *const WCHAR = RUSTCONV_WSTR_96A296D224F2.as_ptr();
    let mut package: *mut MSIPACKAGE = ::core::ptr::null_mut::<MSIPACKAGE>();
    let mut row: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();
    let mut nameW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut r: UINT = 0;

    if name.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    nameW = strdupAtoW(name as LPCSTR) as *mut WCHAR;
    if nameW.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }

    package = msihandle2msiinfo(hinst, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut value: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
        let mut tmp: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
        let mut remote: MSIHANDLE = 0;
        let mut len: DWORD = 0;

        remote = msi_get_remote(hinst);
        if remote == 0 {
            free(nameW as *mut ::core::ffi::c_void);
            return ERROR_INVALID_HANDLE as UINT;
        }

        {
            let mut code: DWORD = 0;

            if remote_GetProperty_guarded(
                Some(rpc_filter),
                ::core::ptr::addr_of_mut!(code),
                ::core::ptr::addr_of_mut!(r),
                remote,
                nameW as LPCWSTR,
                ::core::ptr::addr_of_mut!(value),
                ::core::ptr::addr_of_mut!(len),
            ) == 0
            {
                r = code as UINT;
            }
        }

        free(nameW as *mut ::core::ffi::c_void);

        if r == 0 {
            /* String might contain embedded nulls.
             * Native returns the correct size but truncates the string. */
            tmp = calloc(
                1,
                (len.wrapping_add(1 as DWORD))
                    .wrapping_mul(::core::mem::size_of::<WCHAR>() as DWORD),
            ) as *mut WCHAR;
            if tmp.is_null() {
                midl_user_free(value as *mut ::core::ffi::c_void);
                return ERROR_OUTOFMEMORY as UINT;
            }
            lstrcpyW(tmp as LPWSTR, value as LPCWSTR);

            r = msi_strncpyWtoA(
                tmp,
                len as ::core::ffi::c_int,
                buf,
                sz,
                TRUE as ::core::ffi::c_int,
            );

            free(tmp as *mut ::core::ffi::c_void);
        }
        midl_user_free(value as *mut ::core::ffi::c_void);
        return r;
    }

    row = get_property_row((*package).db, nameW);
    if !row.is_null() {
        value = msi_record_get_string(row, 1 as UINT, ::core::ptr::addr_of_mut!(len));
    }

    r = msi_strncpyWtoA(
        value,
        len,
        buf,
        sz,
        FALSE as ::core::ffi::c_int,
    );

    free(nameW as *mut ::core::ffi::c_void);
    if !row.is_null() {
        msiobj_release(::core::ptr::addr_of_mut!((*row).hdr));
    }
    msiobj_release(::core::ptr::addr_of_mut!((*package).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetPropertyW(hinst: MSIHANDLE, name: *const WCHAR, buf: *mut WCHAR, sz: *mut DWORD) -> UINT {
    let mut value: *const WCHAR = RUSTCONV_WSTR_96A296D224F2.as_ptr();
    let mut package: *mut MSIPACKAGE;
    let mut row: *mut MSIRECORD;
    let mut len: core::ffi::c_int = 0;
    let mut r: UINT = core::mem::zeroed();

    if name.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    package = msihandle2msiinfo(hinst, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut value: *mut WCHAR = core::ptr::null_mut();
        let mut tmp: *mut WCHAR = core::ptr::null_mut();
        let mut remote: MSIHANDLE;
        let mut len: DWORD = 0;

        remote = msi_get_remote(hinst);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }

        {
            let mut code: DWORD = 0;

            if remote_GetProperty_guarded(
                Some(rpc_filter),
                core::ptr::addr_of_mut!(code),
                core::ptr::addr_of_mut!(r),
                remote,
                name as LPCWSTR,
                core::ptr::addr_of_mut!(value),
                core::ptr::addr_of_mut!(len),
            ) == 0
            {
                r = code as UINT;
            }
        }

        if r == 0 {
            /* String might contain embedded nulls.
             * Native returns the correct size but truncates the string. */
            tmp = calloc(
                (1 as size_t) as _,
                (((len + 1) as size_t)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as _,
            ) as *mut WCHAR;
            if tmp.is_null() {
                midl_user_free(value as *mut core::ffi::c_void);
                return ERROR_OUTOFMEMORY as UINT;
            }
            lstrcpyW(tmp as LPWSTR, value as LPCWSTR);

            r = msi_strncpyW(tmp, len as core::ffi::c_int, buf, sz);

            free(tmp as *mut core::ffi::c_void);
        }
        midl_user_free(value as *mut core::ffi::c_void);
        return r;
    }

    row = get_property_row((*package).db, name);
    if !row.is_null() {
        value = msi_record_get_string(row, 1 as UINT, core::ptr::addr_of_mut!(len));
    }

    r = msi_strncpyW(value, len, buf, sz);

    if !row.is_null() {
        msiobj_release(core::ptr::addr_of_mut!((*row).hdr));
    }
    msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_GetActiveDatabase(hinst: MSIHANDLE) -> MSIHANDLE {
    MsiGetActiveDatabase(hinst)
}
#[no_mangle]
pub unsafe extern "C" fn s_remote_GetProperty(
    hinst: MSIHANDLE,
    property: LPCWSTR,
    value: *mut LPWSTR,
    size: *mut DWORD,
) -> UINT {
    let mut empty: [WCHAR; 1] = [0; 1];
    let mut r: UINT;

    *size = 0 as DWORD;
    r = MsiGetPropertyW(
        hinst,
        property as *const WCHAR,
        core::ptr::addr_of_mut!(empty) as *mut WCHAR,
        size,
    );
    if r == ERROR_MORE_DATA as UINT {
        *size = (*size).wrapping_add(1);
        *value = midl_user_allocate(
            (*size as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        if (*value).is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
        r = MsiGetPropertyW(hinst, property as *const WCHAR, *value, size);
    }
    return r;
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_SetProperty(
    hinst: MSIHANDLE,
    property: LPCWSTR,
    value: LPCWSTR,
) -> UINT {
    MsiSetPropertyW(hinst, property, value)
}
#[no_mangle]
pub unsafe extern "C" fn s_remote_ProcessMessage(
    mut hinst: MSIHANDLE,
    mut message: INSTALLMESSAGE,
    mut remote_rec: *mut wire_record,
) -> core::ffi::c_int {
    let mut rec: MSIHANDLE = 0;
    let mut ret: core::ffi::c_int = 0;
    let mut r: UINT = 0;
    r = unmarshal_record(remote_rec, core::ptr::addr_of_mut!(rec));
    if r != 0 {
        return r as core::ffi::c_int;
    }
    ret = MsiProcessMessage(hinst, message, rec) as core::ffi::c_int;
    MsiCloseHandle(rec);
    return ret;
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_DoAction(hinst: MSIHANDLE, action: LPCWSTR) -> UINT {
    MsiDoActionW(hinst, action)
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_Sequence(
    hinst: MSIHANDLE,
    table: LPCWSTR,
    sequence: i32,
) -> UINT {
    MsiSequenceW(hinst, table, sequence)
}
#[no_mangle]
pub unsafe extern "C" fn s_remote_GetTargetPath(hinst: MSIHANDLE, folder: LPCWSTR, value: *mut LPWSTR) -> UINT {
    let mut empty: [WCHAR; 1] = [0; 1];
    let mut size: DWORD = 0;
    let mut r: UINT;

    r = MsiGetTargetPathW(hinst, folder, core::ptr::addr_of_mut!(empty) as LPWSTR, core::ptr::addr_of_mut!(size));
    if r == ERROR_MORE_DATA {
        size = size.wrapping_add(1);
        *value = midl_user_allocate((size as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as LPWSTR;
        if (*value).is_null() {
            return ERROR_OUTOFMEMORY;
        }
        r = MsiGetTargetPathW(hinst, folder, *value, core::ptr::addr_of_mut!(size));
    }
    return r;
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_SetTargetPath(
    hinst: MSIHANDLE,
    folder: LPCWSTR,
    value: LPCWSTR,
) -> UINT {
    MsiSetTargetPathW(hinst, folder, value)
}
#[no_mangle]
pub unsafe extern "C" fn s_remote_GetSourcePath(hinst: MSIHANDLE, folder: LPCWSTR, value: *mut LPWSTR) -> UINT {
    let mut empty: [WCHAR; 1] = [0; 1];
    let mut size: DWORD = 1 as DWORD;
    let mut r: UINT = 0;

    r = MsiGetSourcePathW(hinst, folder, core::ptr::addr_of_mut!(empty) as LPWSTR, core::ptr::addr_of_mut!(size));
    if r == ERROR_MORE_DATA as UINT {
        size = size.wrapping_add(1);
        *value = midl_user_allocate(
            (size as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        if (*value).is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
        r = MsiGetSourcePathW(hinst, folder, *value, core::ptr::addr_of_mut!(size));
    }
    return r;
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_GetMode(hinst: MSIHANDLE, mode: MSIRUNMODE) -> BOOL {
    MsiGetMode(hinst, mode)
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_SetMode(
    hinst: MSIHANDLE,
    mode: MSIRUNMODE,
    state: BOOL,
) -> UINT {
    MsiSetMode(hinst, mode, state)
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_GetFeatureState(
    hinst: MSIHANDLE,
    feature: LPCWSTR,
    installed: *mut INSTALLSTATE,
    action: *mut INSTALLSTATE,
) -> UINT {
    MsiGetFeatureStateW(hinst, feature, installed, action)
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_SetFeatureState(
    hinst: MSIHANDLE,
    feature: LPCWSTR,
    state: INSTALLSTATE,
) -> UINT {
    MsiSetFeatureStateW(hinst, feature, state)
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_GetComponentState(
    hinst: MSIHANDLE,
    component: LPCWSTR,
    installed: *mut INSTALLSTATE,
    action: *mut INSTALLSTATE,
) -> UINT {
    MsiGetComponentStateW(hinst, component, installed, action)
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_SetComponentState(
    hinst: MSIHANDLE,
    component: LPCWSTR,
    state: INSTALLSTATE,
) -> UINT {
    MsiSetComponentStateW(hinst, component, state)
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_GetLanguage(hinst: MSIHANDLE) -> LANGID {
    MsiGetLanguage(hinst)
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_SetInstallLevel(hinst: MSIHANDLE, level: i32) -> UINT {
    MsiSetInstallLevel(hinst, level)
}
#[no_mangle]
pub unsafe extern "C" fn s_remote_FormatRecord(hinst: MSIHANDLE, remote_rec: *mut wire_record, value: *mut LPWSTR) -> UINT {
    let mut empty: [WCHAR; 1] = [0; 1];
    let mut size: DWORD = 0;
    let mut rec: MSIHANDLE = 0;
    let mut r: UINT = 0;

    r = unmarshal_record(remote_rec, core::ptr::addr_of_mut!(rec));
    if r != 0 {
        return r;
    }

    r = MsiFormatRecordW(hinst, rec, core::ptr::addr_of_mut!(empty) as LPWSTR, core::ptr::addr_of_mut!(size));
    if r == ERROR_MORE_DATA {
        size = size.wrapping_add(1);
        *value = midl_user_allocate((size as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T)) as LPWSTR;
        if (*value).is_null() {
            MsiCloseHandle(rec);
            return ERROR_OUTOFMEMORY;
        }
        r = MsiFormatRecordW(hinst, rec, *value, core::ptr::addr_of_mut!(size));
    }

    MsiCloseHandle(rec);
    return r;
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_EvaluateCondition(
    hinst: MSIHANDLE,
    condition: LPCWSTR,
) -> MSICONDITION {
    MsiEvaluateConditionW(hinst, condition)
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_GetFeatureCost(
    hinst: MSIHANDLE,
    feature: LPCWSTR,
    cost_tree: MSICOSTTREE,
    state: INSTALLSTATE,
    cost: *mut INT,
) -> UINT {
    MsiGetFeatureCostW(hinst, feature, cost_tree, state, cost)
}
#[no_mangle]
pub unsafe extern "C" fn s_remote_EnumComponentCosts(hinst: MSIHANDLE, component: LPCWSTR, index: DWORD, state: INSTALLSTATE, drive: LPWSTR, cost: *mut INT, temp: *mut INT) -> UINT {
    let mut size: DWORD = 3;
    return MsiEnumComponentCostsW(hinst, component, index, state, drive, core::ptr::addr_of_mut!(size), cost, temp);
}
#[no_mangle]
pub unsafe extern "C" fn msi_package_add_info(
    mut package: *mut MSIPACKAGE,
    mut context: DWORD,
    mut options: DWORD,
    mut property: LPCWSTR,
    mut value: LPWSTR,
) -> UINT {
    let _entry_type_size = ::core::mem::size_of::<MSISOURCELISTINFO>();
    let mut info: *mut MSISOURCELISTINFO = ::core::ptr::null_mut::<MSISOURCELISTINFO>();
    info = ((*package).sourcelist_info.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(MSISOURCELISTINFO, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut MSISOURCELISTINFO;
    while &raw mut (*info).entry != &raw mut (*package).sourcelist_info {
        if wcscmp((*info).value as *const wchar_t, value as *const wchar_t) == 0 {
            return ERROR_SUCCESS as UINT;
        }
        info = ((*info).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(MSISOURCELISTINFO, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut MSISOURCELISTINFO;
    }
    info = malloc(::core::mem::size_of::<MSISOURCELISTINFO>() as size_t)
        as *mut MSISOURCELISTINFO;
    if info.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }
    (*info).context = context;
    (*info).options = options;
    (*info).property = property;
    (*info).value = wcsdup(value as *const wchar_t) as LPWSTR;
    list_add_head(&raw mut (*package).sourcelist_info, &raw mut (*info).entry);
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn msi_package_add_media_disk(
    package: *mut MSIPACKAGE,
    context: DWORD,
    options: DWORD,
    disk_id: DWORD,
    volume_label: LPWSTR,
    disk_prompt: LPWSTR,
) -> UINT {
    let mut disk: *mut MSIMEDIADISK = core::ptr::null_mut();
    disk = ((*package).sourcelist_media.next as *mut u8)
        .sub(core::mem::offset_of!(MSIMEDIADISK, entry)) as *mut MSIMEDIADISK;
    while core::ptr::addr_of_mut!((*disk).entry) != core::ptr::addr_of_mut!((*package).sourcelist_media) {
        if (*disk).disk_id == disk_id {
            return ERROR_SUCCESS as UINT;
        }
        disk = ((*disk).entry.next as *mut u8)
            .sub(core::mem::offset_of!(MSIMEDIADISK, entry)) as *mut MSIMEDIADISK;
    }

    disk = malloc(core::mem::size_of::<MSIMEDIADISK>() as usize)
        as *mut MSIMEDIADISK;
    if disk.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }

    (*disk).context = context;
    (*disk).options = options;
    (*disk).disk_id = disk_id;
    (*disk).volume_label = wcsdup(volume_label as *const u16) as LPWSTR;
    (*disk).disk_prompt = wcsdup(disk_prompt as *const u16) as LPWSTR;
    list_add_head(
        core::ptr::addr_of_mut!((*package).sourcelist_media),
        core::ptr::addr_of_mut!((*disk).entry),
    );

    return ERROR_SUCCESS as UINT;
}
