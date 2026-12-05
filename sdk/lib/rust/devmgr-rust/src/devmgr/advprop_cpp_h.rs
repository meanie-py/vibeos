use crate::prelude::*;
use crate::devmgr::api_cpp_h::hDllInstance;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_049C207C6551: [WCHAR; 25] = [0x0043, 0x004D, 0x005F, 0x0044, 0x0045, 0x0056, 0x0043, 0x0041, 0x0050, 0x005F, 0x0045, 0x004A, 0x0045, 0x0043, 0x0054, 0x0053, 0x0055, 0x0050, 0x0050, 0x004F, 0x0052, 0x0054, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_04C09302302A: [WCHAR; 9] = [0x0025, 0x0073, 0x0020, 0x002D, 0x003E, 0x0020, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_0656169815BE: [WCHAR; 21] = [0x0043, 0x004D, 0x005F, 0x0044, 0x0045, 0x0056, 0x0043, 0x0041, 0x0050, 0x005F, 0x004E, 0x004F, 0x004E, 0x0044, 0x0059, 0x004E, 0x0041, 0x004D, 0x0049, 0x0043, 0x0000];
pub static CPP_COM_WSTR_0A54D5746620: [WCHAR; 20] = [0x0043, 0x004D, 0x005F, 0x0044, 0x0045, 0x0056, 0x0043, 0x0041, 0x0050, 0x005F, 0x0052, 0x0045, 0x004D, 0x004F, 0x0056, 0x0041, 0x0042, 0x004C, 0x0045, 0x0000];
pub static CPP_COM_WSTR_0E5BC1FF6F5E: [WCHAR; 36] = [0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x003A, 0x0020, 0x0052, 0x0065, 0x0074, 0x0072, 0x0069, 0x0065, 0x0076, 0x0069, 0x006E, 0x0067, 0x0020, 0x0074, 0x0068, 0x0065, 0x0020, 0x0076, 0x0061, 0x006C, 0x0075, 0x0065, 0x0020, 0x0066, 0x0061, 0x0069, 0x006C, 0x0065, 0x0064, 0x0021, 0x0000];
pub static CPP_COM_WSTR_1265D3B71F8A: [WCHAR; 23] = [0x0043, 0x004F, 0x004E, 0x0046, 0x0049, 0x0047, 0x0046, 0x004C, 0x0041, 0x0047, 0x005F, 0x004F, 0x004B, 0x0052, 0x0045, 0x004D, 0x004F, 0x0056, 0x0045, 0x0052, 0x004F, 0x004D, 0x0000];
pub static CPP_COM_WSTR_14BFF50E5916: [WCHAR; 19] = [0x0050, 0x0044, 0x0043, 0x0041, 0x0050, 0x005F, 0x0044, 0x0030, 0x005F, 0x0053, 0x0055, 0x0050, 0x0050, 0x004F, 0x0052, 0x0054, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_162152672948: [WCHAR; 27] = [0x0043, 0x0053, 0x0043, 0x004F, 0x004E, 0x0046, 0x0049, 0x0047, 0x0046, 0x004C, 0x0041, 0x0047, 0x005F, 0x0044, 0x004F, 0x005F, 0x004E, 0x004F, 0x0054, 0x005F, 0x0043, 0x0052, 0x0045, 0x0041, 0x0054, 0x0045, 0x0000];
pub static CPP_COM_WSTR_166CE3E467E6: [WCHAR; 19] = [0x0044, 0x0065, 0x0076, 0x004D, 0x0067, 0x0072, 0x0044, 0x0065, 0x0076, 0x0043, 0x0068, 0x0061, 0x006E, 0x0067, 0x0065, 0x0053, 0x0075, 0x0062, 0x0000];
pub static CPP_COM_WSTR_181895D51D74: [WCHAR; 6] = [0x0025, 0x0030, 0x0038, 0x006C, 0x0078, 0x0000];
pub static CPP_COM_WSTR_1D1A1455C497: [WCHAR; 29] = [0x0050, 0x0044, 0x0043, 0x0041, 0x0050, 0x005F, 0x0057, 0x0041, 0x004B, 0x0045, 0x005F, 0x0046, 0x0052, 0x004F, 0x004D, 0x005F, 0x0044, 0x0030, 0x005F, 0x0053, 0x0055, 0x0050, 0x0050, 0x004F, 0x0052, 0x0054, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_2153E0EE784F: [WCHAR; 13] = [0x0055, 0x0070, 0x0070, 0x0065, 0x0072, 0x0046, 0x0069, 0x006C, 0x0074, 0x0065, 0x0072, 0x0073, 0x0000];
pub static CPP_COM_WSTR_24788125A37A: [WCHAR; 19] = [0x0043, 0x004F, 0x004E, 0x0046, 0x0049, 0x0047, 0x0046, 0x004C, 0x0041, 0x0047, 0x005F, 0x0052, 0x0045, 0x004D, 0x004F, 0x0056, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_26116C7EF9B2: [WCHAR; 24] = [0x0043, 0x004F, 0x004E, 0x0046, 0x0049, 0x0047, 0x0046, 0x004C, 0x0041, 0x0047, 0x005F, 0x004E, 0x004F, 0x0052, 0x0045, 0x004D, 0x004F, 0x0056, 0x0045, 0x0045, 0x0058, 0x0049, 0x0054, 0x0000];
pub static CPP_COM_WSTR_2686FD5513FE: [WCHAR; 8] = [0x0030, 0x0078, 0x0025, 0x0030, 0x0038, 0x006C, 0x0078, 0x0000];
pub static CPP_COM_WSTR_28FF379EC5E0: [WCHAR; 17] = [0x0044, 0x004E, 0x005F, 0x004E, 0x0054, 0x005F, 0x0045, 0x004E, 0x0055, 0x004D, 0x0045, 0x0052, 0x0041, 0x0054, 0x004F, 0x0052, 0x0000];
pub static CPP_COM_WSTR_29CD31886DAA: [WCHAR; 3] = [0x0044, 0x0033, 0x0000];
pub static CPP_COM_WSTR_2EDCE91E5661: [WCHAR; 19] = [0x0050, 0x0044, 0x0043, 0x0041, 0x0050, 0x005F, 0x0044, 0x0033, 0x005F, 0x0053, 0x0055, 0x0050, 0x0050, 0x004F, 0x0052, 0x0054, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_3500FDC8D4BE: [WCHAR; 26] = [0x0043, 0x004F, 0x004E, 0x0046, 0x0049, 0x0047, 0x0046, 0x004C, 0x0041, 0x0047, 0x005F, 0x004D, 0x0041, 0x004E, 0x0055, 0x0041, 0x004C, 0x005F, 0x0049, 0x004E, 0x0053, 0x0054, 0x0041, 0x004C, 0x004C, 0x0000];
pub static CPP_COM_WSTR_37264CDBFF3C: [WCHAR; 15] = [0x0044, 0x004E, 0x005F, 0x0042, 0x0041, 0x0044, 0x005F, 0x0050, 0x0041, 0x0052, 0x0054, 0x0049, 0x0041, 0x004C, 0x0000];
pub static CPP_COM_WSTR_39AA3E16E23E: [WCHAR; 37] = [0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x003A, 0x0020, 0x0041, 0x006C, 0x006C, 0x006F, 0x0063, 0x0061, 0x0074, 0x0069, 0x006E, 0x0067, 0x0020, 0x0074, 0x0068, 0x0065, 0x0020, 0x0062, 0x0075, 0x0066, 0x0066, 0x0065, 0x0072, 0x0020, 0x0066, 0x0061, 0x0069, 0x006C, 0x0065, 0x0064, 0x0021, 0x0000];
pub static CPP_COM_WSTR_3F3617D131EB: [WCHAR; 26] = [0x0043, 0x0053, 0x0043, 0x004F, 0x004E, 0x0046, 0x0049, 0x0047, 0x0046, 0x004C, 0x0041, 0x0047, 0x005F, 0x0044, 0x004F, 0x005F, 0x004E, 0x004F, 0x0054, 0x005F, 0x0053, 0x0054, 0x0041, 0x0052, 0x0054, 0x0000];
pub static CPP_COM_WSTR_3FE2CB546191: [WCHAR; 15] = [0x0044, 0x004E, 0x005F, 0x0045, 0x004E, 0x0055, 0x004D, 0x005F, 0x004C, 0x004F, 0x0041, 0x0044, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_491530C63092: [WCHAR; 19] = [0x0044, 0x004E, 0x005F, 0x0052, 0x004F, 0x004F, 0x0054, 0x005F, 0x0045, 0x004E, 0x0055, 0x004D, 0x0045, 0x0052, 0x0041, 0x0054, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_49952FF4608E: [WCHAR; 19] = [0x0043, 0x004D, 0x005F, 0x0044, 0x0045, 0x0056, 0x0043, 0x0041, 0x0050, 0x005F, 0x0055, 0x004E, 0x0049, 0x0051, 0x0055, 0x0045, 0x0049, 0x0044, 0x0000];
pub static CPP_COM_WSTR_4A683F5F843E: [WCHAR; 21] = [0x0043, 0x004D, 0x005F, 0x0044, 0x0045, 0x0056, 0x0043, 0x0041, 0x0050, 0x005F, 0x0044, 0x004F, 0x0043, 0x004B, 0x0044, 0x0045, 0x0056, 0x0049, 0x0043, 0x0045, 0x0000];
pub static CPP_COM_WSTR_4BFCAAE9CBA7: [WCHAR; 12] = [0x0046, 0x0069, 0x006C, 0x0065, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000];
pub static CPP_COM_WSTR_4CF58D9F7775: [WCHAR; 52] = [0x0053, 0x0059, 0x0053, 0x0054, 0x0045, 0x004D, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C, 0x0053, 0x0065, 0x0074, 0x005C, 0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C, 0x005C, 0x0043, 0x006F, 0x0044, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x0049, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x0073, 0x0000];
pub static CPP_COM_WSTR_4DDACDBDA6A3: [WCHAR; 27] = [0x0043, 0x004D, 0x005F, 0x0044, 0x0045, 0x0056, 0x0043, 0x0041, 0x0050, 0x005F, 0x0048, 0x0041, 0x0052, 0x0044, 0x0057, 0x0041, 0x0052, 0x0045, 0x0044, 0x0049, 0x0053, 0x0041, 0x0042, 0x004C, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_50A2E9419DDF: [WCHAR; 19] = [0x0044, 0x004E, 0x005F, 0x0052, 0x0045, 0x0042, 0x0041, 0x004C, 0x005F, 0x0043, 0x0041, 0x004E, 0x0044, 0x0049, 0x0044, 0x0041, 0x0054, 0x0045, 0x0000];
pub static CPP_COM_WSTR_52402F0EEC02: [WCHAR; 26] = [0x0043, 0x004F, 0x004E, 0x0046, 0x0049, 0x0047, 0x0046, 0x004C, 0x0041, 0x0047, 0x005F, 0x0043, 0x0041, 0x004E, 0x0054, 0x0053, 0x0054, 0x004F, 0x0050, 0x0041, 0x0043, 0x0048, 0x0049, 0x004C, 0x0044, 0x0000];
pub static CPP_COM_WSTR_53628B36AA16: [WCHAR; 13] = [0x0044, 0x004E, 0x005F, 0x004E, 0x0054, 0x005F, 0x0044, 0x0052, 0x0049, 0x0056, 0x0045, 0x0052, 0x0000];
pub static CPP_COM_WSTR_5454D22E8E39: [WCHAR; 15] = [0x004C, 0x0065, 0x0067, 0x0061, 0x006C, 0x0043, 0x006F, 0x0070, 0x0079, 0x0072, 0x0069, 0x0067, 0x0068, 0x0074, 0x0000];
pub static CPP_COM_WSTR_59980FA0C556: [WCHAR; 12] = [0x0044, 0x004E, 0x005F, 0x0046, 0x0049, 0x004C, 0x0054, 0x0045, 0x0052, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_5E90C932D62C: [WCHAR; 17] = [0x0044, 0x004E, 0x005F, 0x004C, 0x0045, 0x0047, 0x0041, 0x0043, 0x0059, 0x005F, 0x0044, 0x0052, 0x0049, 0x0056, 0x0045, 0x0052, 0x0000];
pub static CPP_COM_WSTR_5FA78C9AEFDD: [WCHAR; 19] = [0x0044, 0x004E, 0x005F, 0x004E, 0x004F, 0x0054, 0x005F, 0x0046, 0x0049, 0x0052, 0x0053, 0x0054, 0x005F, 0x0054, 0x0049, 0x004D, 0x0045, 0x0045, 0x0000];
pub static CPP_COM_WSTR_64C9FD7E19C6: [WCHAR; 25] = [0x0043, 0x004F, 0x004E, 0x0046, 0x0049, 0x0047, 0x0046, 0x004C, 0x0041, 0x0047, 0x005F, 0x0046, 0x0041, 0x0049, 0x004C, 0x0045, 0x0044, 0x0049, 0x004E, 0x0053, 0x0054, 0x0041, 0x004C, 0x004C, 0x0000];
pub static CPP_COM_WSTR_65F105B3DF8A: [WCHAR; 20] = [0x0043, 0x004F, 0x004E, 0x0046, 0x0049, 0x0047, 0x0046, 0x004C, 0x0041, 0x0047, 0x005F, 0x004E, 0x0045, 0x0054, 0x005F, 0x0042, 0x004F, 0x004F, 0x0054, 0x0000];
pub static CPP_COM_WSTR_6AC3419A3E2E: [WCHAR; 25] = [0x005C, 0x0056, 0x0061, 0x0072, 0x0046, 0x0069, 0x006C, 0x0065, 0x0049, 0x006E, 0x0066, 0x006F, 0x005C, 0x0054, 0x0072, 0x0061, 0x006E, 0x0073, 0x006C, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000];
pub static CPP_COM_WSTR_6AF5D4B374C5: [WCHAR; 4] = [0x006E, 0x002F, 0x0061, 0x0000];
pub static CPP_COM_WSTR_6DD9DC18BE42: [WCHAR; 16] = [0x0044, 0x004E, 0x005F, 0x004E, 0x0045, 0x0045, 0x0044, 0x005F, 0x0052, 0x0045, 0x0053, 0x0054, 0x0041, 0x0052, 0x0054, 0x0000];
pub static CPP_COM_WSTR_6E08671C35E3: [WCHAR; 11] = [0x0044, 0x004E, 0x005F, 0x0053, 0x0054, 0x0041, 0x0052, 0x0054, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_6FD6A9D2EE3F: [WCHAR; 22] = [0x0043, 0x004D, 0x005F, 0x0044, 0x0045, 0x0056, 0x0043, 0x0041, 0x0050, 0x005F, 0x0052, 0x0041, 0x0057, 0x0044, 0x0045, 0x0056, 0x0049, 0x0043, 0x0045, 0x004F, 0x004B, 0x0000];
pub static CPP_COM_WSTR_73DA41E47C9F: [WCHAR; 18] = [0x0044, 0x004E, 0x005F, 0x0053, 0x0049, 0x004C, 0x0045, 0x004E, 0x0054, 0x005F, 0x0049, 0x004E, 0x0053, 0x0054, 0x0041, 0x004C, 0x004C, 0x0000];
pub static CPP_COM_WSTR_77D7224854AF: [WCHAR; 4] = [0x0053, 0x0025, 0x0075, 0x0000];
pub static CPP_COM_WSTR_7ABC65BDFA30: [WCHAR; 17] = [0x0044, 0x004E, 0x005F, 0x0053, 0x0054, 0x004F, 0x0050, 0x005F, 0x0046, 0x0052, 0x0045, 0x0045, 0x005F, 0x0052, 0x0045, 0x0053, 0x0000];
pub static CPP_COM_WSTR_7AEF52EA46C1: [WCHAR; 14] = [0x0044, 0x004E, 0x005F, 0x0041, 0x0052, 0x004D, 0x005F, 0x0057, 0x0041, 0x004B, 0x0045, 0x0055, 0x0050, 0x0000];
pub static CPP_COM_WSTR_7CF2481EEBDD: [WCHAR; 15] = [0x0043, 0x006F, 0x0049, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x0073, 0x0033, 0x0032, 0x0000];
pub static CPP_COM_WSTR_7E3FCAC7C4CF: [WCHAR; 26] = [0x005C, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0046, 0x0069, 0x006C, 0x0065, 0x0049, 0x006E, 0x0066, 0x006F, 0x005C, 0x0025, 0x0030, 0x0034, 0x0078, 0x0025, 0x0030, 0x0034, 0x0078, 0x005C, 0x0000];
pub static CPP_COM_WSTR_83F1AE8C9D68: [WCHAR; 22] = [0x003C, 0x004E, 0x006F, 0x0074, 0x0020, 0x0069, 0x006D, 0x0070, 0x006C, 0x0065, 0x006D, 0x0065, 0x006E, 0x0074, 0x0065, 0x0064, 0x0020, 0x0079, 0x0065, 0x0074, 0x003E, 0x0000];
pub static CPP_COM_WSTR_8714EDB321DC: [WCHAR; 3] = [0x0044, 0x0031, 0x0000];
pub static CPP_COM_WSTR_8D2CC4A3C33F: [WCHAR; 12] = [0x0044, 0x004E, 0x005F, 0x004D, 0x0046, 0x005F, 0x0043, 0x0048, 0x0049, 0x004C, 0x0044, 0x0000];
pub static CPP_COM_WSTR_8E92DE033DCA: [WCHAR; 26] = [0x0043, 0x004F, 0x004E, 0x0046, 0x0049, 0x0047, 0x0046, 0x004C, 0x0041, 0x0047, 0x005F, 0x0049, 0x0047, 0x004E, 0x004F, 0x0052, 0x0045, 0x005F, 0x0042, 0x004F, 0x004F, 0x0054, 0x005F, 0x004C, 0x0043, 0x0000];
pub static CPP_COM_WSTR_91A9BE6A109D: [WCHAR; 24] = [0x0043, 0x004D, 0x005F, 0x0044, 0x0045, 0x0056, 0x0043, 0x0041, 0x0050, 0x005F, 0x004C, 0x004F, 0x0043, 0x004B, 0x0053, 0x0055, 0x0050, 0x0050, 0x004F, 0x0052, 0x0054, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_9E0C5FFA0C67: [WCHAR; 16] = [0x0052, 0x0065, 0x0062, 0x006F, 0x006F, 0x0074, 0x0020, 0x0072, 0x0065, 0x0071, 0x0075, 0x0069, 0x0072, 0x0065, 0x0064, 0x0000];
pub static CPP_COM_WSTR_9EF518E24D40: [WCHAR; 17] = [0x004D, 0x0061, 0x0074, 0x0063, 0x0068, 0x0069, 0x006E, 0x0067, 0x0044, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x0049, 0x0064, 0x0000];
pub static CPP_COM_WSTR_A2AD63B0DB12: [WCHAR; 19] = [0x0050, 0x0044, 0x0043, 0x0041, 0x0050, 0x005F, 0x0044, 0x0032, 0x005F, 0x0053, 0x0055, 0x0050, 0x0050, 0x004F, 0x0052, 0x0054, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_A6C1E18B5E1C: [WCHAR; 29] = [0x0050, 0x0044, 0x0043, 0x0041, 0x0050, 0x005F, 0x0057, 0x0041, 0x004B, 0x0045, 0x005F, 0x0046, 0x0052, 0x004F, 0x004D, 0x005F, 0x0044, 0x0033, 0x005F, 0x0053, 0x0055, 0x0050, 0x0050, 0x004F, 0x0052, 0x0054, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_A997EB529525: [WCHAR; 28] = [0x0043, 0x004D, 0x005F, 0x0044, 0x0045, 0x0056, 0x0043, 0x0041, 0x0050, 0x005F, 0x0053, 0x0055, 0x0052, 0x0050, 0x0052, 0x0049, 0x0053, 0x0045, 0x0052, 0x0045, 0x004D, 0x004F, 0x0056, 0x0041, 0x004C, 0x004F, 0x004B, 0x0000];
pub static CPP_COM_WSTR_AD81F5A886CD: [WCHAR; 13] = [0x0044, 0x004E, 0x005F, 0x004D, 0x0046, 0x005F, 0x0050, 0x0041, 0x0052, 0x0045, 0x004E, 0x0054, 0x0000];
pub static CPP_COM_WSTR_AEDFC552F3B9: [WCHAR; 22] = [0x0043, 0x0053, 0x0043, 0x004F, 0x004E, 0x0046, 0x0049, 0x0047, 0x0046, 0x004C, 0x0041, 0x0047, 0x005F, 0x0044, 0x0049, 0x0053, 0x0041, 0x0042, 0x004C, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_B1C4F1B1AE83: [WCHAR; 27] = [0x0050, 0x0044, 0x0043, 0x0041, 0x0050, 0x005F, 0x0057, 0x0041, 0x0052, 0x004D, 0x005F, 0x0045, 0x004A, 0x0045, 0x0043, 0x0054, 0x005F, 0x0053, 0x0055, 0x0050, 0x0050, 0x004F, 0x0052, 0x0054, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_B1C9BACBE409: [WCHAR; 12] = [0x0052, 0x0065, 0x0062, 0x006F, 0x006F, 0x0074, 0x0020, 0x006E, 0x006F, 0x0077, 0x003F, 0x0000];
pub static CPP_COM_WSTR_B6C7E0602F31: [WCHAR; 12] = [0x0043, 0x006F, 0x006D, 0x0070, 0x0061, 0x006E, 0x0079, 0x004E, 0x0061, 0x006D, 0x0065, 0x0000];
pub static CPP_COM_WSTR_B791FD3F46F8: [WCHAR; 29] = [0x0050, 0x0044, 0x0043, 0x0041, 0x0050, 0x005F, 0x0057, 0x0041, 0x004B, 0x0045, 0x005F, 0x0046, 0x0052, 0x004F, 0x004D, 0x005F, 0x0044, 0x0031, 0x005F, 0x0053, 0x0055, 0x0050, 0x0050, 0x004F, 0x0052, 0x0054, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_BB4B880F1259: [WCHAR; 20] = [0x0043, 0x004F, 0x004E, 0x0046, 0x0049, 0x0047, 0x0046, 0x004C, 0x0041, 0x0047, 0x005F, 0x0044, 0x0049, 0x0053, 0x0041, 0x0042, 0x004C, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_C435B7906C31: [WCHAR; 14] = [0x0044, 0x004E, 0x005F, 0x0041, 0x0050, 0x004D, 0x005F, 0x0044, 0x0052, 0x0049, 0x0056, 0x0045, 0x0052, 0x0000];
pub static CPP_COM_WSTR_C8EDD2B6216B: [WCHAR; 19] = [0x0044, 0x004E, 0x005F, 0x0050, 0x0052, 0x0049, 0x0056, 0x0041, 0x0054, 0x0045, 0x005F, 0x0050, 0x0052, 0x004F, 0x0042, 0x004C, 0x0045, 0x004D, 0x0000];
pub static CPP_COM_WSTR_CAD9E53F6D0F: [WCHAR; 15] = [0x0044, 0x004E, 0x005F, 0x0048, 0x0041, 0x0053, 0x005F, 0x0050, 0x0052, 0x004F, 0x0042, 0x004C, 0x0045, 0x004D, 0x0000];
pub static CPP_COM_WSTR_CF50C709EDDF: [WCHAR; 17] = [0x0044, 0x004E, 0x005F, 0x004E, 0x0045, 0x0045, 0x0044, 0x0053, 0x005F, 0x004C, 0x004F, 0x0043, 0x004B, 0x0049, 0x004E, 0x0047, 0x0000];
pub static CPP_COM_WSTR_CF798C8ACCE8: [WCHAR; 16] = [0x0044, 0x004E, 0x005F, 0x004E, 0x0045, 0x0045, 0x0044, 0x005F, 0x0054, 0x004F, 0x005F, 0x0045, 0x004E, 0x0055, 0x004D, 0x0000];
pub static CPP_COM_WSTR_D04F00CD0F59: [WCHAR; 10] = [0x0044, 0x004E, 0x005F, 0x004D, 0x0041, 0x004E, 0x0055, 0x0041, 0x004C, 0x0000];
pub static CPP_COM_WSTR_D27AF4D702C6: [WCHAR; 17] = [0x0044, 0x004E, 0x005F, 0x0044, 0x0052, 0x0049, 0x0056, 0x0045, 0x0052, 0x005F, 0x004C, 0x004F, 0x0041, 0x0044, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_D3535013D659: [WCHAR; 19] = [0x0050, 0x0044, 0x0043, 0x0041, 0x0050, 0x005F, 0x0044, 0x0031, 0x005F, 0x0053, 0x0055, 0x0050, 0x0050, 0x004F, 0x0052, 0x0054, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_D67CB1FC9FE8: [WCHAR; 17] = [0x0044, 0x004E, 0x005F, 0x0048, 0x0041, 0x0052, 0x0044, 0x0057, 0x0041, 0x0052, 0x0045, 0x005F, 0x0045, 0x004E, 0x0055, 0x004D, 0x0000];
pub static CPP_COM_WSTR_D6A57AA1B458: [WCHAR; 15] = [0x0044, 0x004E, 0x005F, 0x0044, 0x0049, 0x0053, 0x0041, 0x0042, 0x004C, 0x0045, 0x0041, 0x0042, 0x004C, 0x0045, 0x0000];
pub static CPP_COM_WSTR_D8A561D91B1C: [WCHAR; 13] = [0x0044, 0x004E, 0x005F, 0x0052, 0x0045, 0x004D, 0x004F, 0x0056, 0x0041, 0x0042, 0x004C, 0x0045, 0x0000];
pub static CPP_COM_WSTR_D936DE30D966: [WCHAR; 3] = [0x0044, 0x0030, 0x0000];
pub static CPP_COM_WSTR_DAB0B59F81C1: [WCHAR; 21] = [0x0043, 0x004F, 0x004E, 0x0046, 0x0049, 0x0047, 0x0046, 0x004C, 0x0041, 0x0047, 0x005F, 0x0052, 0x0045, 0x0049, 0x004E, 0x0053, 0x0054, 0x0041, 0x004C, 0x004C, 0x0000];
pub static CPP_COM_WSTR_DB4D58CB9C92: [WCHAR; 18] = [0x0044, 0x004E, 0x005F, 0x0044, 0x0052, 0x0049, 0x0056, 0x0045, 0x0052, 0x005F, 0x0042, 0x004C, 0x004F, 0x0043, 0x004B, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_DD0F81B828CD: [WCHAR; 18] = [0x0044, 0x004E, 0x005F, 0x0041, 0x0050, 0x004D, 0x005F, 0x0045, 0x004E, 0x0055, 0x004D, 0x0045, 0x0052, 0x0041, 0x0054, 0x004F, 0x0052, 0x0000];
pub static CPP_COM_WSTR_E24383774857: [WCHAR; 25] = [0x0044, 0x004E, 0x005F, 0x0043, 0x0048, 0x0049, 0x004C, 0x0044, 0x005F, 0x0057, 0x0049, 0x0054, 0x0048, 0x005F, 0x0049, 0x004E, 0x0056, 0x0041, 0x004C, 0x0049, 0x0044, 0x005F, 0x0049, 0x0044, 0x0000];
pub static CPP_COM_WSTR_E37C38DCB4D1: [WCHAR; 24] = [0x0043, 0x004D, 0x005F, 0x0044, 0x0045, 0x0056, 0x0043, 0x0041, 0x0050, 0x005F, 0x0053, 0x0049, 0x004C, 0x0045, 0x004E, 0x0054, 0x0049, 0x004E, 0x0053, 0x0054, 0x0041, 0x004C, 0x004C, 0x0000];
pub static CPP_COM_WSTR_E95E7ACD9405: [WCHAR; 17] = [0x0044, 0x004E, 0x005F, 0x0042, 0x004F, 0x004F, 0x0054, 0x005F, 0x004C, 0x004F, 0x0047, 0x005F, 0x0050, 0x0052, 0x004F, 0x0042, 0x0000];
pub static CPP_COM_WSTR_EBA292923663: [WCHAR; 45] = [0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x003A, 0x0020, 0x0047, 0x0065, 0x0074, 0x0074, 0x0069, 0x006E, 0x0067, 0x0020, 0x0074, 0x0068, 0x0065, 0x0020, 0x0073, 0x0069, 0x007A, 0x0065, 0x0020, 0x0066, 0x0061, 0x0069, 0x006C, 0x0065, 0x0064, 0x0021, 0x0020, 0x0028, 0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x003A, 0x0020, 0x0025, 0x006C, 0x0064, 0x0029, 0x0000];
pub static CPP_COM_WSTR_EE45E1629E16: [WCHAR; 17] = [0x0044, 0x004E, 0x005F, 0x004E, 0x004F, 0x005F, 0x0053, 0x0048, 0x004F, 0x0057, 0x005F, 0x0049, 0x004E, 0x005F, 0x0044, 0x004D, 0x0000];
pub static CPP_COM_WSTR_EEA952C6436F: [WCHAR; 19] = [0x0044, 0x004E, 0x005F, 0x0057, 0x0049, 0x004C, 0x004C, 0x005F, 0x0042, 0x0045, 0x005F, 0x0052, 0x0045, 0x004D, 0x004F, 0x0056, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_EF28081D5741: [WCHAR; 3] = [0x0044, 0x0032, 0x0000];
pub static CPP_COM_WSTR_EFF5DA493311: [WCHAR; 31] = [0x0045, 0x0072, 0x0072, 0x006F, 0x0072, 0x003A, 0x0020, 0x0055, 0x006E, 0x0073, 0x0075, 0x0070, 0x0070, 0x006F, 0x0072, 0x0074, 0x0065, 0x0064, 0x0020, 0x0076, 0x0061, 0x006C, 0x0075, 0x0065, 0x0020, 0x0074, 0x0079, 0x0070, 0x0065, 0x0021, 0x0000];
pub static CPP_COM_WSTR_F3D4CE45EE9B: [WCHAR; 14] = [0x004E, 0x006F, 0x0074, 0x0020, 0x0073, 0x0070, 0x0065, 0x0063, 0x0069, 0x0066, 0x0069, 0x0065, 0x0064, 0x0000];
pub static CPP_COM_WSTR_F7E3ACFD800D: [WCHAR; 13] = [0x004C, 0x006F, 0x0077, 0x0065, 0x0072, 0x0046, 0x0069, 0x006C, 0x0074, 0x0065, 0x0072, 0x0073, 0x0000];
pub static CPP_COM_WSTR_F8136A8531A7: [WCHAR; 29] = [0x0050, 0x0044, 0x0043, 0x0041, 0x0050, 0x005F, 0x0057, 0x0041, 0x004B, 0x0045, 0x005F, 0x0046, 0x0052, 0x004F, 0x004D, 0x005F, 0x0044, 0x0032, 0x005F, 0x0053, 0x0055, 0x0050, 0x0050, 0x004F, 0x0052, 0x0054, 0x0045, 0x0044, 0x0000];
pub static CPP_COM_WSTR_FC51E3D7500C: [WCHAR; 12] = [0x0049, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072, 0x0033, 0x0032, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
static DISPLAY_DEV_NODE_FLAGS_UNUSED_MARKER: u8 = 0;


unsafe extern "system" fn EnumDeviceDriverFilesCallback(Context: PVOID, Notification: UINT, Param1: UINT_PTR, Param2: UINT_PTR) -> UINT {
    let mut li: LVITEM = core::mem::zeroed();
    let EnumDriverFilesContext: PENUMDRIVERFILES_CONTEXT = Context as PENUMDRIVERFILES_CONTEXT;

    li.mask = LVIF_TEXT | LVIF_STATE;
    li.iItem = ((*EnumDriverFilesContext).nCount) as i32;
    (*EnumDriverFilesContext).nCount += 1;
    li.iSubItem = 0;
    li.state = if li.iItem == 0 { LVIS_SELECTED } else { 0 };
    li.stateMask = LVIS_SELECTED;
    li.pszText = Param1 as LPWSTR;
    let _ = ListView_InsertItem!((*EnumDriverFilesContext).hDriversListView, core::ptr::addr_of_mut!(li));
    return NO_ERROR;
}

unsafe extern "C" fn UpdateDriverDetailsDlg(hwndDlg: HWND, hDriversListView: HWND, dap: PDEVADVPROP_INFO) {
    let DeviceInfoSet: HDEVINFO;
    let DeviceInfoData: PSP_DEVINFO_DATA;
    let mut DriverInfoData: SP_DRVINFO_DATA = core::mem::zeroed();
    let mut EnumDriverFilesContext: ENUMDRIVERFILES_CONTEXT = core::mem::zeroed();

    if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE {
        DeviceInfoSet = (*dap).CurrentDeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).CurrentDeviceInfoData);
    } else {
        DeviceInfoSet = (*dap).DeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).DeviceInfoData);
    }

    /* set the device image */
    SendDlgItemMessage(
        hwndDlg,
        (IDC_DEVICON as i32),
        STM_SETICON,
        (*dap).hDevIcon as WPARAM,
        0,
    );

    /* set the device name edit control text */
    SetDlgItemText(
        hwndDlg,
        (IDC_DEVNAME as i32),
        (*dap).szDevName.as_ptr(),
    );

    /* fill the driver files list view */
    EnumDriverFilesContext.hDriversListView = hDriversListView;
    EnumDriverFilesContext.nCount = 0;

    let _ = ListView_DeleteAllItems!(EnumDriverFilesContext.hDriversListView);
    DriverInfoData.cbSize = core::mem::size_of::<SP_DRVINFO_DATA>() as DWORD;
    if FindCurrentDriver(
        DeviceInfoSet,
        DeviceInfoData,
        core::ptr::addr_of_mut!(DriverInfoData),
    ) != 0
        && SetupDiSetSelectedDriver(
            DeviceInfoSet,
            DeviceInfoData,
            core::ptr::addr_of_mut!(DriverInfoData),
        ) != 0
    {
        let mut queueHandle: HSPFILEQ;

        queueHandle = SetupOpenFileQueue();
        if queueHandle != (INVALID_HANDLE_VALUE as HSPFILEQ) {
            let mut DeviceInstallParams: SP_DEVINSTALL_PARAMS = core::mem::zeroed();
            DeviceInstallParams.cbSize = core::mem::size_of::<SP_DEVINSTALL_PARAMS>() as DWORD;
            if SetupDiGetDeviceInstallParams(
                DeviceInfoSet,
                DeviceInfoData,
                core::ptr::addr_of_mut!(DeviceInstallParams),
            ) != 0
            {
                DeviceInstallParams.FileQueue = queueHandle;
                DeviceInstallParams.Flags |= DI_NOVCP;

                if SetupDiSetDeviceInstallParams(
                    DeviceInfoSet,
                    DeviceInfoData,
                    core::ptr::addr_of_mut!(DeviceInstallParams),
                ) != 0
                    && SetupDiCallClassInstaller(
                        DIF_INSTALLDEVICEFILES,
                        DeviceInfoSet,
                        DeviceInfoData,
                    ) != 0
                {
                    let mut scanResult: DWORD = 0;
                    let mut rcClient: RECT = core::mem::zeroed();
                    let mut lvc: LVCOLUMN = core::mem::zeroed();

                    /* enumerate the driver files */
                    SetupScanFileQueue(
                        queueHandle,
                        SPQ_SCAN_USE_CALLBACK,
                        core::ptr::null_mut(),
                        Some(EnumDeviceDriverFilesCallback),
                        (core::ptr::addr_of_mut!(EnumDriverFilesContext)).cast(),
                        core::ptr::addr_of_mut!(scanResult),
                    );

                    /* update the list view column width */
                    GetClientRect(
                        hDriversListView,
                        core::ptr::addr_of_mut!(rcClient),
                    );
                    lvc.mask = LVCF_WIDTH;
                    lvc.cx = rcClient.right;
                    let _ = ListView_SetColumn!(
                        hDriversListView,
                        0,
                        core::ptr::addr_of_mut!(lvc),
                    );

                    /* highlight the first item from list */
                    if ListView_GetSelectedCount!(hDriversListView) != 0 {
                        let _ = ListView_SetItemState!(
                            hDriversListView,
                            0,
                            LVIS_FOCUSED | LVIS_SELECTED,
                            LVIS_FOCUSED | LVIS_SELECTED,
                        );
                    }
                }
            }

            SetupCloseFileQueue(queueHandle);
        }
    }
}

unsafe extern "C" fn UpdateDriverVersionInfoDetails(hwndDlg: HWND, lpszDriverPath: LPCWSTR) {
    let mut dwHandle: DWORD = 0;
    let mut dwVerInfoSize: DWORD = 0;
    let mut lpData: LPVOID = core::ptr::null_mut();
    let mut lpInfo: LPVOID = core::ptr::null_mut();
    let mut uInfoLen: UINT = 0;
    let mut dwLangId: DWORD = 0;
    let mut szLangInfo: [WCHAR; 255] = [0u16; 255];
    let mut szLangPath: [WCHAR; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
    let mut lpCompanyName: LPWSTR = core::ptr::null_mut();
    let mut lpFileVersion: LPWSTR = core::ptr::null_mut();
    let mut lpLegalCopyright: LPWSTR = core::ptr::null_mut();
    let mut lpDigitalSigner: LPWSTR = core::ptr::null_mut();
    let mut uBufLen: UINT = 0;
    let mut szNotAvailable: [WCHAR; 255] = [0u16; 255];

    'done: {
        /* extract version info from selected file */
        dwVerInfoSize = GetFileVersionInfoSize(lpszDriverPath,
                                               core::ptr::addr_of_mut!(dwHandle));
        if dwVerInfoSize == 0 {
            break 'done;
        }

        lpData = HeapAlloc(GetProcessHeap(),
                           HEAP_ZERO_MEMORY,
                           (dwVerInfoSize) as SIZE_T);
        if lpData.is_null() {
            break 'done;
        }

        if GetFileVersionInfo(lpszDriverPath,
                                dwHandle,
                                dwVerInfoSize,
                                lpData) == 0
        {
            break 'done;
        }

        if VerQueryValue(lpData,
                           CPP_COM_WSTR_6AC3419A3E2E.as_ptr(),
                           core::ptr::addr_of_mut!(lpInfo),
                           core::ptr::addr_of_mut!(uInfoLen)) == 0
        {
            break 'done;
        }

        dwLangId = *(lpInfo as *const DWORD);
        _swprintf(szLangInfo.as_mut_ptr(), CPP_COM_WSTR_7E3FCAC7C4CF.as_ptr(),
                  LOWORD!(dwLangId) as c_uint, HIWORD!(dwLangId) as c_uint); // C promotes WORD varargs

        /* read CompanyName */
        wcscpy(szLangPath.as_mut_ptr(), szLangInfo.as_mut_ptr());
        wcscat(szLangPath.as_mut_ptr(), CPP_COM_WSTR_B6C7E0602F31.as_ptr());

        VerQueryValue(lpData,
                      szLangPath.as_mut_ptr(),
                      core::ptr::addr_of_mut!(lpCompanyName) as *mut LPVOID,
                      core::ptr::addr_of_mut!(uBufLen) as PUINT);

        /* read FileVersion */
        wcscpy(szLangPath.as_mut_ptr(), szLangInfo.as_mut_ptr());
        wcscat(szLangPath.as_mut_ptr(), CPP_COM_WSTR_4BFCAAE9CBA7.as_ptr());

        VerQueryValue(lpData,
                      szLangPath.as_mut_ptr(),
                      core::ptr::addr_of_mut!(lpFileVersion) as *mut LPVOID,
                      core::ptr::addr_of_mut!(uBufLen) as PUINT);

        /* read LegalTrademarks */
        wcscpy(szLangPath.as_mut_ptr(), szLangInfo.as_mut_ptr());
        wcscat(szLangPath.as_mut_ptr(), CPP_COM_WSTR_5454D22E8E39.as_ptr());

        VerQueryValue(lpData,
                      szLangPath.as_mut_ptr(),
                      core::ptr::addr_of_mut!(lpLegalCopyright) as *mut LPVOID,
                      core::ptr::addr_of_mut!(uBufLen) as PUINT);

        /* TODO: read digital signer info */
    }

    // done:
    if LoadString(hDllInstance,
                    IDS_NOTAVAILABLE,
                    szNotAvailable.as_mut_ptr(),
                    (core::mem::size_of::<[WCHAR; 255]>() / core::mem::size_of::<WCHAR>()) as i32) == 0
    {
        wcscpy(szNotAvailable.as_mut_ptr(), CPP_COM_WSTR_6AF5D4B374C5.as_ptr());
    }

    /* update labels */
    if lpCompanyName.is_null() {
        lpCompanyName = szNotAvailable.as_mut_ptr();
    }
    SetDlgItemText(hwndDlg,
                   (IDC_FILEPROVIDER as i32),
                   lpCompanyName);

    if lpFileVersion.is_null() {
        lpFileVersion = szNotAvailable.as_mut_ptr();
    }
    SetDlgItemText(hwndDlg,
                   (IDC_FILEVERSION as i32),
                   lpFileVersion);

    if lpLegalCopyright.is_null() {
        lpLegalCopyright = szNotAvailable.as_mut_ptr();
    }
    SetDlgItemText(hwndDlg,
                   (IDC_FILECOPYRIGHT as i32),
                   lpLegalCopyright);

    if lpDigitalSigner.is_null() {
        lpDigitalSigner = szNotAvailable.as_mut_ptr();
    }
    SetDlgItemText(hwndDlg,
                   (IDC_DIGITALSIGNER as i32),
                   lpDigitalSigner);

    /* release version info */
    if !lpData.is_null() {
        HeapFree(GetProcessHeap(),
                 0,
                 lpData);
    }
}

unsafe extern "system" fn DriverDetailsDlgProc(
    hwndDlg: HWND,
    uMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> INT_PTR {
    let mut dap: PDEVADVPROP_INFO = GetWindowLongPtr(hwndDlg, DWLP_USER) as PDEVADVPROP_INFO;
    let mut Ret: INT_PTR = (FALSE) as INT_PTR;

    if dap != core::ptr::null_mut() || uMsg == WM_INITDIALOG {
        match uMsg {
            x if x == WM_COMMAND => {
                match (LOWORD!(wParam)) as u32 {
                    x if (x) as u32 == IDOK || (x) as u32 == IDCANCEL => {
                        EndDialog(hwndDlg, (IDOK) as INT_PTR);
                    }
                    _ => {}
                }
            }

            x if x == WM_CLOSE => {
                EndDialog(hwndDlg, (IDCANCEL) as INT_PTR);
            }

            x if x == WM_INITDIALOG => {
                let mut lvc: LV_COLUMN = core::mem::zeroed();
                let mut hDriversListView: HWND;
                let mut szBuffer: [WCHAR; 260] = [0; 260];

                dap = lParam as PDEVADVPROP_INFO;
                if dap != core::ptr::null_mut() {
                    SetWindowLongPtr(hwndDlg, DWLP_USER, (dap as DWORD_PTR) as LONG_PTR);

                    hDriversListView = GetDlgItem(hwndDlg, (IDC_DRIVERFILES as i32));

                    /* add a column to the list view control */
                    lvc.mask = LVCF_FMT | LVCF_WIDTH;
                    lvc.fmt = (LVCFMT_LEFT as i32);
                    lvc.cx = 0;
                    ListView_InsertColumn!(
                        hDriversListView,
                        0,
                        core::ptr::addr_of_mut!(lvc),
                    );

                    UpdateDriverDetailsDlg(hwndDlg, hDriversListView, dap);

                    if ListView_GetItemCount!(hDriversListView) == 0 {
                        if LoadStringW(
                            hDllInstance,
                            IDS_NODRIVERS,
                            szBuffer.as_mut_ptr(),
                            (_countof!(szBuffer)) as i32,
                        ) != 0
                        {
                            MessageBoxW(
                                hwndDlg,
                                szBuffer.as_mut_ptr(),
                                (*dap).szDevName.as_mut_ptr(),
                                MB_OK,
                            );
                        }
                        EndDialog(hwndDlg, (IDCANCEL) as INT_PTR);
                    }
                }

                Ret = (TRUE) as INT_PTR;
            }

            x if x == WM_NOTIFY => {
                let pnmhdr: LPNMHDR = lParam as LPNMHDR;

                match ((*pnmhdr).code) as i32 {
                    x if (x) as u32 == (LVN_ITEMCHANGED) as u32 => {
                        let pnmv: LPNMLISTVIEW = lParam as LPNMLISTVIEW;
                        let hDriversListView: HWND = GetDlgItem(
                            hwndDlg,
                            (IDC_DRIVERFILES as i32),
                        );

                        if ListView_GetSelectedCount!(hDriversListView) == 0 {
                            /* nothing is selected - empty the labels */
                            SetDlgItemText(
                                hwndDlg,
                                (IDC_FILEPROVIDER as i32),
                                core::ptr::null_mut(),
                            );
                            SetDlgItemText(
                                hwndDlg,
                                (IDC_FILEVERSION as i32),
                                core::ptr::null_mut(),
                            );
                            SetDlgItemText(
                                hwndDlg,
                                (IDC_FILECOPYRIGHT as i32),
                                core::ptr::null_mut(),
                            );
                            SetDlgItemText(
                                hwndDlg,
                                (IDC_DIGITALSIGNER as i32),
                                core::ptr::null_mut(),
                            );
                        } else if (*pnmv).uNewState != 0 {
                            /* extract version info and update the labels */
                            let mut szDriverPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

                            ListView_GetItemText!(
                                hDriversListView,
                                (*pnmv).iItem,
                                (*pnmv).iSubItem,
                                szDriverPath.as_mut_ptr(),
                                _countof!(szDriverPath),
                            );

                            UpdateDriverVersionInfoDetails(hwndDlg, szDriverPath.as_mut_ptr());
                        }
                    }
                    _ => {}
                }
            }

            _ => {}
        }
    }

    Ret
}

unsafe extern "system" fn UninstallDriverDlgProc(hwndDlg: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> INT_PTR {
    let mut dap: PDEVADVPROP_INFO;
    let mut Ret: INT_PTR = (FALSE) as INT_PTR;

    dap = GetWindowLongPtr(hwndDlg, DWLP_USER) as PDEVADVPROP_INFO;

    if !dap.is_null() || uMsg == WM_INITDIALOG {
        if uMsg == WM_INITDIALOG {
            dap = lParam as PDEVADVPROP_INFO;
            if !dap.is_null() {
                SetWindowLongPtr(hwndDlg, DWLP_USER, (dap as DWORD_PTR) as LONG_PTR);

                /* Set the device image */
                SendDlgItemMessage(hwndDlg,
                                   (IDC_DEVICON as i32),
                                   STM_SETICON,
                                   (*dap).hDevIcon as WPARAM,
                                   0);

                /* Set the device name */
                SetDlgItemText(hwndDlg,
                               (IDC_DEVNAME as i32),
                               ((*dap).szDevName).as_ptr());
            }

            Ret = (TRUE) as INT_PTR;
        } else if uMsg == WM_COMMAND {
            if LOWORD!(wParam) == (IDOK as u16) {
                EndDialog(hwndDlg, (IDOK) as INT_PTR);
            } else if LOWORD!(wParam) == (IDCANCEL as u16) {
                EndDialog(hwndDlg, (IDCANCEL) as INT_PTR);
            }
        } else if uMsg == WM_CLOSE {
            EndDialog(hwndDlg, (IDCANCEL) as INT_PTR);
        }
    }

    Ret
}

unsafe extern "C" fn UninstallDriver(hwndDlg: HWND, dap: PDEVADVPROP_INFO) {
    let mut RemoveDevParams: SP_REMOVEDEVICE_PARAMS = core::mem::zeroed();

    if DialogBoxParam(hDllInstance,
                       MAKEINTRESOURCE!(IDD_UNINSTALLDRIVER),
                       hwndDlg,
                       Some(UninstallDriverDlgProc),
                       dap as LPARAM) == IDCANCEL as INT_PTR {
        return;
    }

    RemoveDevParams.ClassInstallHeader.cbSize = core::mem::size_of::<SP_CLASSINSTALL_HEADER>() as DWORD;
    RemoveDevParams.ClassInstallHeader.InstallFunction = DIF_REMOVE;
    RemoveDevParams.Scope = DI_REMOVEDEVICE_GLOBAL;
    RemoveDevParams.HwProfile = 0;

    SetupDiSetClassInstallParamsW((*dap).DeviceInfoSet,
                                  core::ptr::addr_of_mut!((*dap).DeviceInfoData),
                                  core::ptr::addr_of_mut!(RemoveDevParams.ClassInstallHeader) as PSP_CLASSINSTALL_HEADER,
                                  core::mem::size_of::<SP_REMOVEDEVICE_PARAMS>() as DWORD);

    SetupDiCallClassInstaller(DIF_REMOVE,
                              (*dap).DeviceInfoSet,
                              core::ptr::addr_of_mut!((*dap).DeviceInfoData));

    SetupDiSetClassInstallParamsW((*dap).DeviceInfoSet,
                                  core::ptr::addr_of_mut!((*dap).DeviceInfoData),
                                  core::ptr::null_mut(),
                                  0);
}

unsafe extern "C" fn UpdateDriver(hwndDlg: HWND, dap: PDEVADVPROP_INFO) {
    let mut Privileges: TOKEN_PRIVILEGES = core::mem::zeroed();
    let mut hToken: HANDLE = core::ptr::null_mut();
    let mut dwReboot: DWORD = 0;
    let mut NeedReboot: BOOL = (FALSE) as BOOL;

    // Better use InstallDevInst:
    //     BOOL
    //     WINAPI
    //     InstallDevInst(
    //         HWND hWnd,
    //         LPWSTR wszDeviceId,
    //         BOOL bUpdate,
    //         DWORD *dwReboot);
    // See: http://comp.os.ms-windows.programmer.win32.narkive.com/J8FTd4KK/signature-of-undocumented-installdevinstex

    if InstallDevInst(hwndDlg, ((*dap).szDeviceID).as_ptr(), (TRUE) as BOOL, core::ptr::addr_of_mut!(dwReboot)) == 0 {
        return;
    }

    if NeedReboot == (FALSE as BOOL) {
        return;
    }

    //FIXME: load text from resource file
    if MessageBoxW(hwndDlg, CPP_COM_WSTR_B1C9BACBE409.as_ptr(), CPP_COM_WSTR_9E0C5FFA0C67.as_ptr(), MB_YESNO | MB_ICONQUESTION) != (IDYES as i32) {
        return;
    }

    if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, core::ptr::addr_of_mut!(hToken)) == 0 {
        return;
    }

    /* Get the LUID for the Shutdown privilege */
    if LookupPrivilegeValueW(core::ptr::null_mut(), SE_SHUTDOWN_NAME, core::ptr::addr_of_mut!(Privileges.Privileges[0].Luid)) == 0 {
        CloseHandle(hToken);
        return;
    }

    /* Assign the Shutdown privilege to our process */
    Privileges.PrivilegeCount = 1;
    Privileges.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;

    if AdjustTokenPrivileges(hToken, (FALSE) as BOOL, core::ptr::addr_of_mut!(Privileges), 0, core::ptr::null_mut(), core::ptr::null_mut()) == 0 {
        CloseHandle(hToken);
        return;
    }

    /* Finally shut down the system */
    if ExitWindowsEx(EWX_REBOOT, SHTDN_REASON_MAJOR_OTHER | SHTDN_REASON_MINOR_OTHER | SHTDN_REASON_FLAG_PLANNED) == 0 {
        CloseHandle(hToken);
    }
}

unsafe extern "C" fn UpdateDriverDlg(hwndDlg: HWND, dap: PDEVADVPROP_INFO) {
    let DeviceInfoSet: HDEVINFO;
    let DeviceInfoData: PSP_DEVINFO_DATA;
    let mut dwStatus: DWORD = 0;
    let mut dwProblem: DWORD = 0;
    let cr: CONFIGRET;

    if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE {
        DeviceInfoSet = (*dap).CurrentDeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).CurrentDeviceInfoData);
    } else {
        DeviceInfoSet = (*dap).DeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).DeviceInfoData);
    }

    /* set the device image */
    SendDlgItemMessage(hwndDlg,
                       (IDC_DEVICON as i32),
                       STM_SETICON,
                       (*dap).hDevIcon as WPARAM,
                       0);

    /* set the device name edit control text */
    SetDlgItemText(hwndDlg,
                   (IDC_DEVNAME as i32),
                   (*dap).szDevName.as_mut_ptr());

    /* query the driver provider */
    if GetDriverProviderString(DeviceInfoSet,
                                DeviceInfoData,
                                (*dap).szTemp.as_mut_ptr(),
                                (core::mem::size_of_val(&(*dap).szTemp) / core::mem::size_of_val(&(*dap).szTemp[0 as usize])) as DWORD) != 0
    {
        SetDlgItemText(hwndDlg,
                       (IDC_DRVPROVIDER as i32),
                       (*dap).szTemp.as_mut_ptr());
    }

    /* query the driver date */
    if GetDriverDateString(DeviceInfoSet,
                            DeviceInfoData,
                            (*dap).szTemp.as_mut_ptr(),
                            (core::mem::size_of_val(&(*dap).szTemp) / core::mem::size_of_val(&(*dap).szTemp[0 as usize])) as DWORD) != 0
    {
        SetDlgItemText(hwndDlg,
                       (IDC_DRVDATE as i32),
                       (*dap).szTemp.as_mut_ptr());
    }

    /* query the driver version */
    if GetDriverVersionString(DeviceInfoSet,
                               DeviceInfoData,
                               (*dap).szTemp.as_mut_ptr(),
                               (core::mem::size_of_val(&(*dap).szTemp) / core::mem::size_of_val(&(*dap).szTemp[0 as usize])) as DWORD) != 0
    {
        SetDlgItemText(hwndDlg,
                       (IDC_DRVVERSION as i32),
                       (*dap).szTemp.as_mut_ptr());
    }

    /* Disable the Uninstall button if the driver cannot be removed */
    cr = CM_Get_DevNode_Status_Ex(core::ptr::addr_of_mut!(dwStatus),
                                  core::ptr::addr_of_mut!(dwProblem),
                                  (*dap).DeviceInfoData.DevInst,
                                  0,
                                  (*dap).hMachine);
    if cr == CR_SUCCESS {
        if (dwStatus & DN_ROOT_ENUMERATED) != 0 &&
            (dwStatus & DN_DISABLEABLE) == 0
        {
            EnableWindow(GetDlgItem(hwndDlg, (IDC_UNINSTALLDRIVER as i32)), (FALSE) as BOOL);
        }
    }
}

unsafe extern "system" fn AdvProcDriverDlgProc(
    hwndDlg: HWND,
    uMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> INT_PTR {
    let mut dap: PDEVADVPROP_INFO;
    let mut Ret: INT_PTR = (FALSE) as INT_PTR;

    dap = GetWindowLongPtr(hwndDlg, DWLP_USER) as PDEVADVPROP_INFO;

    if !dap.is_null() || uMsg == WM_INITDIALOG {
        match uMsg {
            WM_COMMAND => {
                match (LOWORD!(wParam)) as u32 {
                    IDC_DRIVERDETAILS => {
                        DialogBoxParam(
                            hDllInstance,
                            MAKEINTRESOURCE!(IDD_DRIVERDETAILS),
                            hwndDlg,
                            Some(DriverDetailsDlgProc),
                            (dap as ULONG_PTR) as LPARAM,
                        );
                    }
                    IDC_UPDATEDRIVER => {
                        UpdateDriver(hwndDlg, dap);
                    }
                    IDC_ROLLBACKDRIVER => {
                        // FIXME
                    }
                    IDC_UNINSTALLDRIVER => {
                        UninstallDriver(hwndDlg, dap);
                    }
                    _ => {}
                }
            }

            WM_NOTIFY => {
                let hdr: *mut NMHDR = lParam as *mut NMHDR;
                match ((*hdr).code) as i32 {
                    PSN_APPLY => {}
                    _ => {}
                }
            }

            WM_INITDIALOG => {
                dap = (*(lParam as LPPROPSHEETPAGE)).lParam as PDEVADVPROP_INFO;
                if !dap.is_null() {
                    SetWindowLongPtr(hwndDlg, DWLP_USER, (dap as DWORD_PTR) as LONG_PTR);

                    UpdateDriverDlg(hwndDlg, dap);
                }
                EnableWindow(GetDlgItem(hwndDlg, (IDC_ROLLBACKDRIVER as i32)), (FALSE) as BOOL);
                Ret = (TRUE) as INT_PTR;
            }

            _ => {}
        }
    }

    Ret
}

unsafe extern "C" fn SetListViewText(hwnd: HWND, iItem: INT, lpText: LPCWSTR) {
    let mut li: LVITEM = core::mem::zeroed();

    li.mask = LVIF_TEXT | LVIF_STATE;
    li.iItem = iItem;
    li.iSubItem = 0;
    li.state = 0; //(li.iItem == 0 ? LVIS_SELECTED : 0);
    li.stateMask = LVIS_SELECTED;
    li.pszText = lpText as LPWSTR;
    let _ = ListView_InsertItem!(hwnd, core::ptr::addr_of_mut!(li));
}

unsafe extern "C" fn UpdateDetailsDlg(hwndDlg: HWND, dap: PDEVADVPROP_INFO) {
    let mut hwndComboBox: HWND = core::ptr::null_mut();
    let mut hwndListView: HWND = core::ptr::null_mut();
    let mut lvc: LV_COLUMN = core::mem::zeroed();
    let mut rcClient: RECT = core::mem::zeroed();

    let mut i: UINT;
    let Properties: [UINT; 24] = [
        IDS_PROP_DEVICEID,
        IDS_PROP_HARDWAREIDS,
        IDS_PROP_COMPATIBLEIDS,
        IDS_PROP_MATCHINGDEVICEID,
        IDS_PROP_SERVICE,
        IDS_PROP_ENUMERATOR,
        IDS_PROP_CAPABILITIES,
        IDS_PROP_DEVNODEFLAGS,
        IDS_PROP_CONFIGFLAGS,
        IDS_PROP_CSCONFIGFLAGS,
        IDS_PROP_EJECTIONRELATIONS,
        IDS_PROP_REMOVALRELATIONS,
        IDS_PROP_BUSRELATIONS,
        IDS_PROP_DEVUPPERFILTERS,
        IDS_PROP_DEVLOWERFILTERS,
        IDS_PROP_CLASSUPPERFILTERS,
        IDS_PROP_CLASSLOWERFILTERS,
        IDS_PROP_CLASSINSTALLER,
        IDS_PROP_CLASSCOINSTALLER,
        IDS_PROP_DEVICECOINSTALLER,
        IDS_PROP_FIRMWAREREVISION,
        IDS_PROP_CURRENTPOWERSTATE,
        IDS_PROP_POWERCAPABILITIES,
        IDS_PROP_POWERSTATEMAPPINGS,
    ];

    /* set the device image */
    SendDlgItemMessage(
        hwndDlg,
        (IDC_DEVICON as i32),
        STM_SETICON,
        (*dap).hDevIcon as WPARAM,
        0,
    );

    /* set the device name edit control text */
    SetDlgItemText(
        hwndDlg,
        (IDC_DEVNAME as i32),
        (*dap).szDevName.as_ptr(),
    );

    hwndComboBox = GetDlgItem(hwndDlg, (IDC_DETAILSPROPNAME as i32));

    hwndListView = GetDlgItem(hwndDlg, (IDC_DETAILSPROPVALUE as i32));

    i = 0;
    while i != (core::mem::size_of_val(&Properties)
        / core::mem::size_of_val(&Properties[0])) as UINT
    {
        /* fill in the device usage combo box */
        if LoadString(
            hDllInstance,
            Properties[i as usize],
            (*dap).szTemp.as_mut_ptr(),
            (core::mem::size_of_val(&(*dap).szTemp)
                / core::mem::size_of_val(&(*dap).szTemp[0])) as i32,
        ) != 0
        {
            SendMessage(
                hwndComboBox,
                CB_ADDSTRING,
                0,
                (*dap).szTemp.as_ptr() as LPARAM,
            );
        }
        i += 1;
    }

    GetClientRect(hwndListView, core::ptr::addr_of_mut!(rcClient));

    /* add a column to the list view control */
    lvc.mask = LVCF_FMT | LVCF_WIDTH;
    lvc.fmt = (LVCFMT_LEFT as i32);
    lvc.cx = rcClient.right;
    let _ = ListView_InsertColumn!(
        hwndListView,
        0,
        core::ptr::addr_of_mut!(lvc),
    );

    SendMessage(
        hwndComboBox,
        CB_SETCURSEL,
        0,
        0,
    );

    SetListViewText(hwndListView, 0, (*dap).szDeviceID.as_ptr());

    SetFocus(hwndComboBox);
}

unsafe extern "C" fn DisplayDevicePropertyText(dap: PDEVADVPROP_INFO, hwndListView: HWND, dwProperty: DWORD) {
    let mut DeviceInfoSet: HDEVINFO = core::mem::zeroed();
    let mut DeviceInfoData: PSP_DEVINFO_DATA = core::ptr::null_mut();
    let mut dwType: DWORD = 0;
    let mut dwSize: DWORD = 0;
    let mut dwValue: DWORD = 0;
    let mut lpBuffer: LPBYTE = core::ptr::null_mut();
    let mut lpStr: LPWSTR = core::ptr::null_mut();
    let mut len: INT = 0;
    let mut index: INT = 0;

    if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE {
        DeviceInfoSet = (*dap).CurrentDeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).CurrentDeviceInfoData);
    } else {
        DeviceInfoSet = (*dap).DeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).DeviceInfoData);
    }

    dwSize = 0;
    SetupDiGetDeviceRegistryProperty(
        DeviceInfoSet,
        DeviceInfoData,
        dwProperty,
        core::ptr::addr_of_mut!(dwType),
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of_mut!(dwSize),
    );
    if dwSize == 0 {
        if GetLastError() != ERROR_FILE_NOT_FOUND {
            _swprintf((*dap).szTemp.as_mut_ptr(), CPP_COM_WSTR_EBA292923663.as_ptr(), GetLastError());
            SetListViewText(hwndListView, 0, (*dap).szTemp.as_ptr());
        }
        return;
    }

    if dwType == REG_SZ {
        dwSize += core::mem::size_of::<WCHAR>() as DWORD;
    }

    lpBuffer = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY,
        (dwSize) as SIZE_T,
    ) as LPBYTE;
    if lpBuffer.is_null() {
        SetListViewText(hwndListView, 0, CPP_COM_WSTR_39AA3E16E23E.as_ptr());
        return;
    }

    if SetupDiGetDeviceRegistryProperty(
        DeviceInfoSet,
        DeviceInfoData,
        dwProperty,
        core::ptr::addr_of_mut!(dwType),
        lpBuffer,
        dwSize,
        core::ptr::addr_of_mut!(dwSize),
    ) != 0
    {
        if dwType == REG_SZ {
            SetListViewText(hwndListView, 0, lpBuffer as LPWSTR);
        } else if dwType == REG_MULTI_SZ {
            lpStr = lpBuffer as LPWSTR;
            index = 0;
            while *lpStr != 0 {
                len = wcslen(lpStr) as INT + 1;

                SetListViewText(hwndListView, index, lpStr);

                lpStr = lpStr.offset(len as isize);
                index += 1;
            }
        } else if dwType == REG_DWORD {
            dwValue = *(lpBuffer as *const DWORD);

            match dwProperty {
                SPDRP_CAPABILITIES => {
                    index = 0;
                    _swprintf((*dap).szTemp.as_mut_ptr(), CPP_COM_WSTR_181895D51D74.as_ptr(), dwValue);
                    SetListViewText(hwndListView, { let t = index; index += 1; t }, (*dap).szTemp.as_ptr());
                    if (dwValue & CM_DEVCAP_LOCKSUPPORTED) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_91A9BE6A109D.as_ptr());
                    }
                    if (dwValue & CM_DEVCAP_EJECTSUPPORTED) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_049C207C6551.as_ptr());
                    }
                    if (dwValue & CM_DEVCAP_REMOVABLE) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_0A54D5746620.as_ptr());
                    }
                    if (dwValue & CM_DEVCAP_DOCKDEVICE) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_4A683F5F843E.as_ptr());
                    }
                    if (dwValue & CM_DEVCAP_UNIQUEID) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_49952FF4608E.as_ptr());
                    }
                    if (dwValue & CM_DEVCAP_SILENTINSTALL) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_E37C38DCB4D1.as_ptr());
                    }
                    if (dwValue & CM_DEVCAP_RAWDEVICEOK) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_6FD6A9D2EE3F.as_ptr());
                    }
                    if (dwValue & CM_DEVCAP_SURPRISEREMOVALOK) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_A997EB529525.as_ptr());
                    }
                    if (dwValue & CM_DEVCAP_HARDWAREDISABLED) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_4DDACDBDA6A3.as_ptr());
                    }
                    if (dwValue & CM_DEVCAP_NONDYNAMIC) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_0656169815BE.as_ptr());
                    }
                }

                SPDRP_CONFIGFLAGS => {
                    index = 0;
                    _swprintf((*dap).szTemp.as_mut_ptr(), CPP_COM_WSTR_181895D51D74.as_ptr(), dwValue);
                    SetListViewText(hwndListView, { let t = index; index += 1; t }, (*dap).szTemp.as_ptr());
                    if (dwValue & CONFIGFLAG_DISABLED) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_BB4B880F1259.as_ptr());
                    }
                    if (dwValue & CONFIGFLAG_REMOVED) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_24788125A37A.as_ptr());
                    }
                    if (dwValue & CONFIGFLAG_MANUAL_INSTALL) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_3500FDC8D4BE.as_ptr());
                    }
                    if (dwValue & CONFIGFLAG_IGNORE_BOOT_LC) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_8E92DE033DCA.as_ptr());
                    }
                    if (dwValue & CONFIGFLAG_NET_BOOT) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_65F105B3DF8A.as_ptr());
                    }
                    if (dwValue & CONFIGFLAG_REINSTALL) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_DAB0B59F81C1.as_ptr());
                    }
                    if (dwValue & CONFIGFLAG_FAILEDINSTALL) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_64C9FD7E19C6.as_ptr());
                    }
                    if (dwValue & CONFIGFLAG_CANTSTOPACHILD) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_52402F0EEC02.as_ptr());
                    }
                    if (dwValue & CONFIGFLAG_OKREMOVEROM) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_1265D3B71F8A.as_ptr());
                    }
                    if (dwValue & CONFIGFLAG_NOREMOVEEXIT) != 0 {
                        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_26116C7EF9B2.as_ptr());
                    }
                }

                _ => {
                    _swprintf((*dap).szTemp.as_mut_ptr(), CPP_COM_WSTR_2686FD5513FE.as_ptr(), dwValue);
                    SetListViewText(hwndListView, 0, (*dap).szTemp.as_ptr());
                }
            }
        } else {
            SetListViewText(hwndListView, 0, CPP_COM_WSTR_EFF5DA493311.as_ptr());
        }
    } else {
        SetListViewText(hwndListView, 0, CPP_COM_WSTR_0E5BC1FF6F5E.as_ptr());
    }

    HeapFree(
        GetProcessHeap(),
        0,
        lpBuffer as LPVOID,
    );
}

unsafe extern "C" fn DisplayDevNodeFlags(dap: PDEVADVPROP_INFO, hwndListView: HWND) {
    let mut dwStatus: DWORD = 0;
    let mut dwProblem: DWORD = 0;
    let mut index: INT;

    CM_Get_DevNode_Status_Ex(
        core::ptr::addr_of_mut!(dwStatus),
        core::ptr::addr_of_mut!(dwProblem),
        (*dap).DeviceInfoData.DevInst,
        0,
        (*dap).hMachine,
    );

    index = 0;
    _swprintf((*dap).szTemp.as_mut_ptr(), CPP_COM_WSTR_181895D51D74.as_ptr(), dwStatus);
    SetListViewText(hwndListView, { let i = index; index += 1; i }, (*dap).szTemp.as_ptr());
    if (dwStatus & DN_ROOT_ENUMERATED) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_491530C63092.as_ptr());
    }
    if (dwStatus & DN_DRIVER_LOADED) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_D27AF4D702C6.as_ptr());
    }
    if (dwStatus & DN_ENUM_LOADED) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_3FE2CB546191.as_ptr());
    }
    if (dwStatus & DN_STARTED) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_6E08671C35E3.as_ptr());
    }
    if (dwStatus & DN_MANUAL) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_D04F00CD0F59.as_ptr());
    }
    if (dwStatus & DN_NEED_TO_ENUM) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_CF798C8ACCE8.as_ptr());
    }
    if (dwStatus & DN_DRIVER_BLOCKED) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_DB4D58CB9C92.as_ptr());
    }
    if (dwStatus & DN_HARDWARE_ENUM) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_D67CB1FC9FE8.as_ptr());
    }
    if (dwStatus & DN_NEED_RESTART) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_6DD9DC18BE42.as_ptr());
    }
    if (dwStatus & DN_CHILD_WITH_INVALID_ID) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_E24383774857.as_ptr());
    }
    if (dwStatus & DN_HAS_PROBLEM) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_CAD9E53F6D0F.as_ptr());
    }
    if (dwStatus & DN_FILTERED) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_59980FA0C556.as_ptr());
    }
    if (dwStatus & DN_LEGACY_DRIVER) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_5E90C932D62C.as_ptr());
    }
    if (dwStatus & DN_DISABLEABLE) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_D6A57AA1B458.as_ptr());
    }
    if (dwStatus & DN_REMOVABLE) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_D8A561D91B1C.as_ptr());
    }
    if (dwStatus & DN_PRIVATE_PROBLEM) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_C8EDD2B6216B.as_ptr());
    }
    if (dwStatus & DN_MF_PARENT) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_AD81F5A886CD.as_ptr());
    }
    if (dwStatus & DN_MF_CHILD) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_8D2CC4A3C33F.as_ptr());
    }
    if (dwStatus & DN_WILL_BE_REMOVED) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_EEA952C6436F.as_ptr());
    }

    if (dwStatus & DN_NOT_FIRST_TIMEE) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_5FA78C9AEFDD.as_ptr());
    }
    if (dwStatus & DN_STOP_FREE_RES) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_7ABC65BDFA30.as_ptr());
    }
    if (dwStatus & DN_REBAL_CANDIDATE) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_50A2E9419DDF.as_ptr());
    }
    if (dwStatus & DN_BAD_PARTIAL) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_37264CDBFF3C.as_ptr());
    }
    if (dwStatus & DN_NT_ENUMERATOR) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_28FF379EC5E0.as_ptr());
    }
    if (dwStatus & DN_NT_DRIVER) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_53628B36AA16.as_ptr());
    }

    if (dwStatus & DN_NEEDS_LOCKING) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_CF50C709EDDF.as_ptr());
    }
    if (dwStatus & DN_ARM_WAKEUP) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_7AEF52EA46C1.as_ptr());
    }
    if (dwStatus & DN_APM_ENUMERATOR) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_DD0F81B828CD.as_ptr());
    }
    if (dwStatus & DN_APM_DRIVER) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_C435B7906C31.as_ptr());
    }
    if (dwStatus & DN_SILENT_INSTALL) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_73DA41E47C9F.as_ptr());
    }
    if (dwStatus & DN_NO_SHOW_IN_DM) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_EE45E1629E16.as_ptr());
    }
    if (dwStatus & DN_BOOT_LOG_PROB) != 0 {
        SetListViewText(hwndListView, { let i = index; index += 1; i }, CPP_COM_WSTR_E95E7ACD9405.as_ptr());
    }
}

unsafe extern "C" fn DisplayDevNodeEnumerator(dap: PDEVADVPROP_INFO, hwndListView: HWND) {
    let mut DeviceInfoData: PSP_DEVINFO_DATA;

    let mut dwType: DWORD = 0;
    let mut szBuffer: [WCHAR; 256] = core::mem::zeroed();
    let mut dwSize: DWORD = (256 as DWORD) * (core::mem::size_of::<WCHAR>() as DWORD);

    if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE {
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).CurrentDeviceInfoData);
    } else {
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).DeviceInfoData);
    }

    CM_Get_DevNode_Registry_Property_ExW(
        (*DeviceInfoData).DevInst,
        CM_DRP_ENUMERATOR_NAME,
        core::ptr::addr_of_mut!(dwType),
        (core::ptr::addr_of_mut!(szBuffer)).cast(),
        core::ptr::addr_of_mut!(dwSize),
        0,
        (*dap).hMachine,
    );

    SetListViewText(hwndListView, 0, core::ptr::addr_of!(szBuffer) as *const WCHAR);
}

unsafe extern "C" fn DisplayCsFlags(dap: PDEVADVPROP_INFO, hwndListView: HWND) {
    let mut dwValue: DWORD = 0;
    let mut index: INT;

    CM_Get_HW_Prof_Flags_Ex(
        (*dap).szDevName.as_mut_ptr(),
        0, /* current hardware profile */
        &mut dwValue as *mut DWORD,
        0,
        (*dap).hMachine,
    );

    index = 0;
    _swprintf((*dap).szTemp.as_mut_ptr(), CPP_COM_WSTR_181895D51D74.as_ptr(), dwValue);
    SetListViewText(hwndListView, { let t = index; index += 1; t }, (*dap).szTemp.as_mut_ptr());

    if dwValue & CSCONFIGFLAG_DISABLED != 0 {
        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_AEDFC552F3B9.as_ptr());
    }

    if dwValue & CSCONFIGFLAG_DO_NOT_CREATE != 0 {
        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_162152672948.as_ptr());
    }

    if dwValue & CSCONFIGFLAG_DO_NOT_START != 0 {
        SetListViewText(hwndListView, { let t = index; index += 1; t }, CPP_COM_WSTR_3F3617D131EB.as_ptr());
    }
}

unsafe extern "C" fn DisplayMatchingDeviceId(dap: PDEVADVPROP_INFO, hwndListView: HWND) {
    let mut DeviceInfoSet: HDEVINFO;
    let mut DeviceInfoData: PSP_DEVINFO_DATA;
    let mut szBuffer: [WCHAR; 256] = [0; 256];
    let mut hKey: HKEY;
    let mut dwSize: DWORD;
    let mut dwType: DWORD = core::mem::zeroed();

    if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE {
        DeviceInfoSet = (*dap).CurrentDeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).CurrentDeviceInfoData);
    } else {
        DeviceInfoSet = (*dap).DeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).DeviceInfoData);
    }

    hKey = SetupDiOpenDevRegKey(
        DeviceInfoSet,
        DeviceInfoData,
        DICS_FLAG_GLOBAL,
        0,
        DIREG_DRV,
        KEY_QUERY_VALUE,
    );
    if hKey != (INVALID_HANDLE_VALUE).cast() {
        dwSize = (256 as usize * core::mem::size_of::<WCHAR>()) as DWORD;
        if RegQueryValueEx(
            hKey,
            CPP_COM_WSTR_9EF518E24D40.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(dwType),
            szBuffer.as_mut_ptr() as LPBYTE,
            core::ptr::addr_of_mut!(dwSize),
        ) == (ERROR_SUCCESS as i32)
        {
            SetListViewText(hwndListView, 0, szBuffer.as_ptr());
        }

        RegCloseKey(hKey);
    }
}

unsafe extern "C" fn DisplayClassCoinstallers(dap: PDEVADVPROP_INFO, hwndListView: HWND) {
    let mut DeviceInfoSet: HDEVINFO;
    let mut DeviceInfoData: PSP_DEVINFO_DATA;
    let mut szClassGuid: [WCHAR; 45] = [0; 45];
    let mut hKey: HKEY = (INVALID_HANDLE_VALUE as usize) as HKEY;
    let mut dwSize: DWORD = 0;
    let mut dwType: DWORD = 0;
    let mut lpBuffer: LPBYTE = core::ptr::null_mut();
    let mut lpStr: LPWSTR;
    let mut index: INT = 0;
    let mut len: INT = 0;
    let mut lError: LONG = 0;

    if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE {
        DeviceInfoSet = (*dap).CurrentDeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).CurrentDeviceInfoData);
    } else {
        DeviceInfoSet = (*dap).DeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).DeviceInfoData);
    }

    dwSize = (45 as DWORD) * (core::mem::size_of::<WCHAR>() as DWORD);
    if SetupDiGetDeviceRegistryProperty(DeviceInfoSet,
                                          DeviceInfoData,
                                          SPDRP_CLASSGUID,
                                          core::ptr::addr_of_mut!(dwType),
                                          szClassGuid.as_mut_ptr() as LPBYTE,
                                          dwSize,
                                          core::ptr::addr_of_mut!(dwSize)) == 0
    {
        return;
    }

    lError = RegOpenKeyExW(HKEY_LOCAL_MACHINE,
                           CPP_COM_WSTR_4CF58D9F7775.as_ptr(),
                           0,
                           GENERIC_READ,
                           core::ptr::addr_of_mut!(hKey));
    if lError != (ERROR_SUCCESS as LONG) {
        return;
    }

    dwSize = 0;
    lError = RegQueryValueEx(hKey,
                             szClassGuid.as_ptr(),
                             core::ptr::null_mut(),
                             core::ptr::addr_of_mut!(dwType),
                             core::ptr::null_mut(),
                             core::ptr::addr_of_mut!(dwSize));

    'done: {
        if lError != (ERROR_SUCCESS as LONG) {
            break 'done;
        }

        if dwSize == 0 {
            break 'done;
        }

        lpBuffer = HeapAlloc(GetProcessHeap(),
                                 HEAP_ZERO_MEMORY,
                                 (dwSize) as SIZE_T) as LPBYTE;

        RegQueryValueEx(hKey,
                    szClassGuid.as_ptr(),
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(dwType),
                    lpBuffer,
                    core::ptr::addr_of_mut!(dwSize));

        lpStr = lpBuffer as LPWSTR;
        index = 0;
        while *lpStr != 0 {
            len = (wcslen(lpStr) as INT) + 1;

            SetListViewText(hwndListView, index, lpStr);

            lpStr = lpStr.offset(len as isize);
            index += 1;
        }
    }

    // done:
    if lpBuffer != core::ptr::null_mut() {
        HeapFree(GetProcessHeap(), 0, lpBuffer as LPVOID);
    }

    if hKey != (INVALID_HANDLE_VALUE).cast() {
        RegCloseKey(hKey);
    }
}

unsafe extern "C" fn DisplayDeviceCoinstallers(dap: PDEVADVPROP_INFO, hwndListView: HWND) {
    let mut DeviceInfoSet: HDEVINFO;
    let mut DeviceInfoData: PSP_DEVINFO_DATA;
    let mut hKey: HKEY;
    let mut dwSize: DWORD;
    let mut dwType: DWORD = core::mem::zeroed();
    let mut lpBuffer: LPBYTE;
    let mut lpStr: LPWSTR;
    let mut index: INT;
    let mut len: INT;

    if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE {
        DeviceInfoSet = (*dap).CurrentDeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).CurrentDeviceInfoData);
    } else {
        DeviceInfoSet = (*dap).DeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).DeviceInfoData);
    }

    hKey = SetupDiOpenDevRegKey(DeviceInfoSet,
                                DeviceInfoData,
                                DICS_FLAG_GLOBAL,
                                0,
                                DIREG_DRV,
                                KEY_QUERY_VALUE);
    if hKey != (INVALID_HANDLE_VALUE).cast() {
        dwSize = 0;
        if RegQueryValueEx(hKey,
                            CPP_COM_WSTR_7CF2481EEBDD.as_ptr(),
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(dwType),
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(dwSize)) == (ERROR_SUCCESS as i32) &&
            dwSize > 0
        {

            lpBuffer = HeapAlloc(GetProcessHeap(),
                                         HEAP_ZERO_MEMORY,
                                         (dwSize) as SIZE_T) as LPBYTE;

            RegQueryValueEx(hKey,
                            CPP_COM_WSTR_7CF2481EEBDD.as_ptr(),
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(dwType),
                            lpBuffer,
                            core::ptr::addr_of_mut!(dwSize));

            lpStr = lpBuffer as LPWSTR;
            index = 0;
            while *lpStr != 0 {
                len = (wcslen(lpStr) as INT) + 1;

                SetListViewText(hwndListView, index, lpStr);

                lpStr = lpStr.offset(len as isize);
                index += 1;
            }

            HeapFree(GetProcessHeap(),
                     0,
                     lpBuffer as *mut core::ffi::c_void);
        }

        RegCloseKey(hKey);
    }
}

unsafe extern "C" fn DisplayClassProperties(dap: PDEVADVPROP_INFO, hwndListView: HWND, lpProperty: LPCWSTR) {
    let DeviceInfoSet: HDEVINFO;
    let DeviceInfoData: PSP_DEVINFO_DATA;
    let mut szClassGuid: [WCHAR; 45] = [0; 45];
    let mut dwSize: DWORD = 0;
    let mut dwType: DWORD = 0;
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut ClassGuid: GUID = core::mem::zeroed();
    let mut lpBuffer: LPBYTE = core::ptr::null_mut();
    let mut lpStr: LPWSTR = core::ptr::null_mut();
    let mut index: INT = 0;
    let mut len: INT;

    if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE
    {
        DeviceInfoSet = (*dap).CurrentDeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).CurrentDeviceInfoData);
    }
    else
    {
        DeviceInfoSet = (*dap).DeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).DeviceInfoData);
    }

    dwSize = 45 * core::mem::size_of::<WCHAR>() as DWORD;
    if SetupDiGetDeviceRegistryProperty(DeviceInfoSet,
                                          DeviceInfoData,
                                          SPDRP_CLASSGUID,
                                          core::ptr::addr_of_mut!(dwType),
                                          szClassGuid.as_mut_ptr() as LPBYTE,
                                          dwSize,
                                          core::ptr::addr_of_mut!(dwSize)) == 0
    {
        return;
    }

    pSetupGuidFromString(szClassGuid.as_mut_ptr(),
                         core::ptr::addr_of_mut!(ClassGuid));

    hKey = SetupDiOpenClassRegKey(core::ptr::addr_of_mut!(ClassGuid),
                                  KEY_QUERY_VALUE);
    if hKey != (INVALID_HANDLE_VALUE).cast()
    {
        dwSize = 0;
        if RegQueryValueEx(hKey,
                            lpProperty,
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(dwType),
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(dwSize)) == (ERROR_SUCCESS as i32) &&
            dwSize > 0
        {
            lpBuffer = HeapAlloc(GetProcessHeap(),
                                         HEAP_ZERO_MEMORY,
                                         dwSize as SIZE_T) as LPBYTE;

            RegQueryValueEx(hKey,
                            lpProperty,
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(dwType),
                            lpBuffer,
                            core::ptr::addr_of_mut!(dwSize));

            if dwType == REG_SZ
            {
                SetListViewText(hwndListView, 0, lpBuffer as LPWSTR);
            }
            else if dwType == REG_MULTI_SZ
            {
                lpStr = lpBuffer as LPWSTR;
                index = 0;
                while *lpStr != 0
                {
                    len = wcslen(lpStr) as INT + 1;

                    SetListViewText(hwndListView, index, lpStr);

                    lpStr = lpStr.offset(len as isize);
                    index += 1;
                }
            }

            HeapFree(GetProcessHeap(),
                     0,
                     lpBuffer as LPVOID);
        }

        RegCloseKey(hKey);
    }
}

unsafe extern "C" fn DisplayDeviceRelations(dap: PDEVADVPROP_INFO, hwndListView: HWND, ulFlags: ULONG) {
    let mut ulLength: ULONG = 0;
    let mut pszBuffer: LPWSTR = core::ptr::null_mut();
    let mut pszStr: LPWSTR;
    let mut index: INT = 0;
    let mut len: INT;
    let mut ret: CONFIGRET;

    ret = CM_Get_Device_ID_List_Size_ExW(core::ptr::addr_of_mut!(ulLength),
                                         (*dap).szDeviceID.as_ptr(),
                                         ulFlags,
                                         core::ptr::null_mut());
    if ret != CR_SUCCESS {
        return;
    }

    pszBuffer = HeapAlloc(GetProcessHeap(),
                                  HEAP_ZERO_MEMORY,
                                  (ulLength as usize * core::mem::size_of::<WCHAR>()) as SIZE_T) as LPWSTR;
    if pszBuffer.is_null() {
        return;
    }

    ret = CM_Get_Device_ID_List_ExW((*dap).szDeviceID.as_ptr(),
                                    pszBuffer,
                                    ulLength,
                                    ulFlags,
                                    core::ptr::null_mut());
    if ret != CR_SUCCESS {
        HeapFree(GetProcessHeap(), 0, pszBuffer as *mut core::ffi::c_void);
        return;
    }

    pszStr = pszBuffer;
    index = 0;
    while *pszStr != 0 {
        len = wcslen(pszStr) as INT + 1;

        SetListViewText(hwndListView, index, pszStr);

        pszStr = pszStr.offset(len as isize);
        index += 1;
    }

    HeapFree(GetProcessHeap(), 0, pszBuffer as *mut core::ffi::c_void);
}

unsafe extern "C" fn DisplayCurrentPowerState(dap: PDEVADVPROP_INFO, hwndListView: HWND) {
    let mut DeviceInfoSet: HDEVINFO;
    let mut DeviceInfoData: PSP_DEVINFO_DATA;
    let mut PowerData: CM_POWER_DATA = core::mem::zeroed();
    let mut dwSize: DWORD;
    let mut dwType: DWORD = core::mem::zeroed();
    let mut lpText: PCWSTR = core::ptr::null();

    if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE {
        DeviceInfoSet = (*dap).CurrentDeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).CurrentDeviceInfoData);
    } else {
        DeviceInfoSet = (*dap).DeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).DeviceInfoData);
    }

    dwSize = core::mem::size_of::<CM_POWER_DATA>() as DWORD;
    if SetupDiGetDeviceRegistryProperty(
        DeviceInfoSet,
        DeviceInfoData,
        SPDRP_DEVICE_POWER_DATA,
        core::ptr::addr_of_mut!(dwType),
        core::ptr::addr_of_mut!(PowerData) as LPBYTE,
        dwSize,
        core::ptr::addr_of_mut!(dwSize),
    ) == 0
    {
        return;
    }

    match PowerData.PD_MostRecentPowerState {
        // case PowerDeviceUnspecified:
        PowerDeviceD0 => {
            lpText = CPP_COM_WSTR_D936DE30D966.as_ptr();
        }

        PowerDeviceD1 => {
            lpText = CPP_COM_WSTR_8714EDB321DC.as_ptr();
        }

        PowerDeviceD2 => {
            lpText = CPP_COM_WSTR_EF28081D5741.as_ptr();
        }

        PowerDeviceD3 => {
            lpText = CPP_COM_WSTR_29CD31886DAA.as_ptr();
        }

        _ => {}
    }

    if lpText != core::ptr::null() {
        SetListViewText(hwndListView, 0, lpText);
    }
}

unsafe extern "C" fn DisplayPowerCapabilities(dap: PDEVADVPROP_INFO, hwndListView: HWND) {
    let DeviceInfoSet: HDEVINFO;
    let DeviceInfoData: PSP_DEVINFO_DATA;
    let mut PowerData: CM_POWER_DATA = core::mem::zeroed();
    let mut dwSize: DWORD;
    let mut dwType: DWORD = core::mem::zeroed();
    let mut index: INT = 0;

    if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE {
        DeviceInfoSet = (*dap).CurrentDeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).CurrentDeviceInfoData);
    } else {
        DeviceInfoSet = (*dap).DeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).DeviceInfoData);
    }

    dwSize = core::mem::size_of::<CM_POWER_DATA>() as DWORD;
    if !(SetupDiGetDeviceRegistryProperty(
        DeviceInfoSet,
        DeviceInfoData,
        SPDRP_DEVICE_POWER_DATA,
        core::ptr::addr_of_mut!(dwType),
        core::ptr::addr_of_mut!(PowerData) as LPBYTE,
        dwSize,
        core::ptr::addr_of_mut!(dwSize),
    ) != 0)
    {
        return;
    }

    if (PowerData.PD_Capabilities & (PDCAP_D0_SUPPORTED as u32)) != 0 {
        SetListViewText(hwndListView, { let _i = index; index += 1; _i }, CPP_COM_WSTR_14BFF50E5916.as_ptr());
    }

    if (PowerData.PD_Capabilities & (PDCAP_D1_SUPPORTED as u32)) != 0 {
        SetListViewText(hwndListView, { let _i = index; index += 1; _i }, CPP_COM_WSTR_D3535013D659.as_ptr());
    }

    if (PowerData.PD_Capabilities & (PDCAP_D2_SUPPORTED as u32)) != 0 {
        SetListViewText(hwndListView, { let _i = index; index += 1; _i }, CPP_COM_WSTR_A2AD63B0DB12.as_ptr());
    }

    if (PowerData.PD_Capabilities & (PDCAP_D3_SUPPORTED as u32)) != 0 {
        SetListViewText(hwndListView, { let _i = index; index += 1; _i }, CPP_COM_WSTR_2EDCE91E5661.as_ptr());
    }

    if (PowerData.PD_Capabilities & (PDCAP_WAKE_FROM_D0_SUPPORTED as u32)) != 0 {
        SetListViewText(hwndListView, { let _i = index; index += 1; _i }, CPP_COM_WSTR_1D1A1455C497.as_ptr());
    }

    if (PowerData.PD_Capabilities & (PDCAP_WAKE_FROM_D1_SUPPORTED as u32)) != 0 {
        SetListViewText(hwndListView, { let _i = index; index += 1; _i }, CPP_COM_WSTR_B791FD3F46F8.as_ptr());
    }

    if (PowerData.PD_Capabilities & (PDCAP_WAKE_FROM_D2_SUPPORTED as u32)) != 0 {
        SetListViewText(hwndListView, { let _i = index; index += 1; _i }, CPP_COM_WSTR_F8136A8531A7.as_ptr());
    }

    if (PowerData.PD_Capabilities & (PDCAP_WAKE_FROM_D3_SUPPORTED as u32)) != 0 {
        SetListViewText(hwndListView, { let _i = index; index += 1; _i }, CPP_COM_WSTR_A6C1E18B5E1C.as_ptr());
    }

    if (PowerData.PD_Capabilities & (PDCAP_WARM_EJECT_SUPPORTED as u32)) != 0 {
        SetListViewText(hwndListView, { let _i = index; index += 1; _i }, CPP_COM_WSTR_B1C4F1B1AE83.as_ptr());
    }
}
unsafe extern "C" fn DisplayPowerStateMappings(dap: PDEVADVPROP_INFO, hwndListView: HWND) {
    let mut DeviceInfoSet: HDEVINFO;
    let mut DeviceInfoData: PSP_DEVINFO_DATA;
    let mut PowerData: CM_POWER_DATA = core::mem::zeroed();
    let mut dwSize: DWORD;
    let mut dwType: DWORD = 0;
    let mut i: INT;
    let mut PowerState: DEVICE_POWER_STATE;
    let mut szSystemStateBuffer: [WCHAR; 40] = core::mem::zeroed();
    let mut szDeviceStateBuffer: [WCHAR; 40] = core::mem::zeroed();
    let mut szOutBuffer: [WCHAR; 100] = core::mem::zeroed();

    if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE {
        DeviceInfoSet = (*dap).CurrentDeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).CurrentDeviceInfoData);
    } else {
        DeviceInfoSet = (*dap).DeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).DeviceInfoData);
    }

    dwSize = core::mem::size_of::<CM_POWER_DATA>() as DWORD;
    if SetupDiGetDeviceRegistryProperty(
        DeviceInfoSet,
        DeviceInfoData,
        SPDRP_DEVICE_POWER_DATA,
        core::ptr::addr_of_mut!(dwType),
        core::ptr::addr_of_mut!(PowerData) as LPBYTE,
        dwSize,
        core::ptr::addr_of_mut!(dwSize),
    ) == 0
    {
        return;
    }

    i = (PowerSystemWorking) as INT;
    while ((i) as u32) < PowerSystemMaximum {
        PowerState = PowerData.PD_PowerStateMapping[i as usize];
        if (PowerState >= PowerDeviceUnspecified) && (PowerState <= PowerDeviceD3) {
            _swprintf(
                szSystemStateBuffer.as_mut_ptr(),
                CPP_COM_WSTR_77D7224854AF.as_ptr(),
                i - 1,
            );

            match PowerState {
                PowerDeviceUnspecified => {
                    wcscpy(szDeviceStateBuffer.as_mut_ptr(), CPP_COM_WSTR_F3D4CE45EE9B.as_ptr());
                }
                PowerDeviceD0 => {
                    wcscpy(szDeviceStateBuffer.as_mut_ptr(), CPP_COM_WSTR_D936DE30D966.as_ptr());
                }
                PowerDeviceD1 => {
                    wcscpy(szDeviceStateBuffer.as_mut_ptr(), CPP_COM_WSTR_8714EDB321DC.as_ptr());
                }
                PowerDeviceD2 => {
                    wcscpy(szDeviceStateBuffer.as_mut_ptr(), CPP_COM_WSTR_EF28081D5741.as_ptr());
                }
                PowerDeviceD3 => {
                    wcscpy(szDeviceStateBuffer.as_mut_ptr(), CPP_COM_WSTR_29CD31886DAA.as_ptr());
                }
                _ => {}
            }

            _swprintf(
                szOutBuffer.as_mut_ptr(),
                CPP_COM_WSTR_04C09302302A.as_ptr(),
                szSystemStateBuffer.as_ptr(),
                szDeviceStateBuffer.as_ptr(),
            );
            SetListViewText(hwndListView, i, szOutBuffer.as_ptr());
        }
        i += 1;
    }
}

unsafe extern "C" fn DisplayDeviceProperties(dap: PDEVADVPROP_INFO, hwndComboBox: HWND, hwndListView: HWND) {
    let mut Index: INT;

    Index = SendMessage(hwndComboBox,
                             CB_GETCURSEL,
                             0,
                             0) as INT;
    if Index == CB_ERR {
        return;
    }

    let _ = ListView_DeleteAllItems!(hwndListView);

    match Index {
        0 => { /* Device ID */
            SetListViewText(hwndListView, 0, (*dap).szDeviceID.as_ptr());
        }

        1 => { /* Hardware ID */
            DisplayDevicePropertyText(dap,
                                      hwndListView,
                                      SPDRP_HARDWAREID);
        }

        2 => { /* Compatible IDs */
            DisplayDevicePropertyText(dap,
                                      hwndListView,
                                      SPDRP_COMPATIBLEIDS);
        }

        3 => { /* Matching ID */
            DisplayMatchingDeviceId(dap,
                                    hwndListView);
        }

        4 => { /* Service */
            DisplayDevicePropertyText(dap,
                                      hwndListView,
                                      SPDRP_SERVICE);
        }

        5 => { /* Enumerator */
            DisplayDevNodeEnumerator(dap,
                                     hwndListView);
        }

        6 => { /* Capabilities */
            DisplayDevicePropertyText(dap,
                                      hwndListView,
                                      SPDRP_CAPABILITIES);
        }

        7 => { /* Devnode Flags */
            DisplayDevNodeFlags(dap,
                                hwndListView);
        }

        8 => { /* Config Flags */
            DisplayDevicePropertyText(dap,
                                      hwndListView,
                                      SPDRP_CONFIGFLAGS);
        }

        9 => { /* CSConfig Flags */
            DisplayCsFlags(dap,
                           hwndListView);
        }

        10 => { /* Ejection relation */
            DisplayDeviceRelations(dap,
                                   hwndListView,
                                   CM_GETIDLIST_FILTER_EJECTRELATIONS);
        }

        11 => { /* Removal relations */
            DisplayDeviceRelations(dap,
                                   hwndListView,
                                   CM_GETIDLIST_FILTER_REMOVALRELATIONS);
        }

        12 => { /* Bus relation */
            DisplayDeviceRelations(dap,
                                   hwndListView,
                                   CM_GETIDLIST_FILTER_BUSRELATIONS);
        }

        13 => { /* Device Upper Filters */
            DisplayDevicePropertyText(dap,
                                      hwndListView,
                                      SPDRP_UPPERFILTERS);
        }

        14 => { /* Device Lower Filters */
            DisplayDevicePropertyText(dap,
                                      hwndListView,
                                      SPDRP_LOWERFILTERS);
        }

        15 => { /* Class Upper Filters */
            DisplayClassProperties(dap,
                                   hwndListView,
                                   CPP_COM_WSTR_2153E0EE784F.as_ptr());
        }

        16 => { /* Class Lower Filters */
            DisplayClassProperties(dap,
                                   hwndListView,
                                   CPP_COM_WSTR_F7E3ACFD800D.as_ptr());
        }

        17 => { /* Class Installer */
            DisplayClassProperties(dap,
                                   hwndListView,
                                   CPP_COM_WSTR_FC51E3D7500C.as_ptr());
        }

        18 => { /* Class Coinstaller */
            DisplayClassCoinstallers(dap,
                                     hwndListView);
        }

        19 => { /* Device Coinstaller */
            DisplayDeviceCoinstallers(dap,
                                      hwndListView);
        }

        21 => { /* Current Power State */
            DisplayCurrentPowerState(dap,
                                     hwndListView);
        }

        22 => { /* Power Capabilities */
            DisplayPowerCapabilities(dap,
                                     hwndListView);
        }

        23 => { /* Power State Mappings */
            DisplayPowerStateMappings(dap,
                                      hwndListView);
        }

        _ => {
            SetListViewText(hwndListView, 0, CPP_COM_WSTR_83F1AE8C9D68.as_ptr());
        }
    }
}
unsafe extern "system" fn AdvProcDetailsDlgProc(hwndDlg: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> INT_PTR {
    let mut dap: PDEVADVPROP_INFO;
    let mut Ret: INT_PTR = (FALSE) as INT_PTR;

    dap = GetWindowLongPtr(hwndDlg, DWLP_USER) as PDEVADVPROP_INFO;

    if !dap.is_null() || uMsg == WM_INITDIALOG {
        'sw: {
            match uMsg {
                WM_CONTEXTMENU => {
                    if wParam as HWND == GetDlgItem(hwndDlg, (IDC_DETAILSPROPVALUE as i32)) {
                        let mut szColName: [u16; 255] = [0; 255];

                        if LoadStringW(hDllInstance, IDS_COPY, szColName.as_mut_ptr(), (_countof!(szColName)) as i32) == 0 {
                            break 'sw;
                        }

                        let nSelectedItems: INT = ListView_GetSelectedCount!(wParam as HWND) as INT; // C: UINT -> INT, implicit
                        let pt = POINT { x: GET_X_LPARAM!(lParam), y: GET_Y_LPARAM!(lParam) };
                        let hPopup: HMENU = CreatePopupMenu();

                        AppendMenuW(hPopup, MF_STRING, (IDS_MENU_COPY) as UINT_PTR, szColName.as_mut_ptr());

                        if nSelectedItems <= 0 {
                            EnableMenuItem(hPopup, IDS_MENU_COPY, MF_BYCOMMAND | MF_GRAYED);
                        }

                        TrackPopupMenu(hPopup, TPM_LEFTALIGN, pt.x, pt.y, 0, hwndDlg, core::ptr::null_mut());
                        DestroyMenu(hPopup);
                        Ret = (TRUE) as INT_PTR;
                    }
                }

                WM_COMMAND => {
                    'sw2: {
                        match (LOWORD!(wParam)) as u32 {
                            IDC_DETAILSPROPNAME => {
                                if HIWORD!(wParam) == (CBN_SELCHANGE as u16) {
                                    DisplayDeviceProperties(
                                        dap,
                                        GetDlgItem(hwndDlg, (IDC_DETAILSPROPNAME as i32)),
                                        GetDlgItem(hwndDlg, (IDC_DETAILSPROPVALUE as i32)),
                                    );
                                }
                            }

                            IDS_MENU_COPY => {
                                let hwndListView: HWND = GetDlgItem(hwndDlg, (IDC_DETAILSPROPVALUE as i32));
                                let nSelectedItems: INT = ListView_GetSelectedCount!(hwndListView) as INT; // C: UINT -> INT, implicit
                                let nSelectedId: INT = ListView_GetSelectionMark!(hwndListView);

                                if nSelectedId < 0 || nSelectedItems <= 0 {
                                    break 'sw2;
                                }

                                let hGlobal: HGLOBAL;
                                let pszBuffer: LPWSTR;
                                let cchSize: SIZE_T = (MAX_PATH + 1) as SIZE_T;

                                hGlobal = GlobalAlloc(GHND, cchSize * (core::mem::size_of::<WCHAR>()) as SIZE_T);
                                if hGlobal.is_null() {
                                    break 'sw2;
                                }
                                pszBuffer = GlobalLock(hGlobal) as LPWSTR;
                                if pszBuffer.is_null() {
                                    GlobalFree(hGlobal);
                                    break 'sw2;
                                }

                                ListView_GetItemText!(
                                    hwndListView,
                                    nSelectedId,
                                    0,
                                    pszBuffer,
                                    cchSize,
                                );
                                /* Ensure NULL-termination */
                                *pszBuffer.add((cchSize - 1) as _) = UNICODE_NULL;

                                GlobalUnlock(hGlobal);

                                if OpenClipboard(core::ptr::null_mut()) != 0 {
                                    EmptyClipboard();
                                    SetClipboardData(CF_UNICODETEXT, hGlobal);
                                    CloseClipboard();
                                    Ret = (TRUE) as INT_PTR;
                                } else {
                                    GlobalFree(hGlobal);
                                }
                            }

                            _ => {}
                        }
                    }
                }

                WM_NOTIFY => {
                    let hdr = lParam as *mut NMHDR;
                    match ((*hdr).code) as i32 {
                        PSN_APPLY => {}
                        _ => {}
                    }
                }

                WM_INITDIALOG => {
                    dap = (*(lParam as LPPROPSHEETPAGE)).lParam as PDEVADVPROP_INFO;
                    if !dap.is_null() {
                        SetWindowLongPtr(hwndDlg, DWLP_USER, (dap as DWORD_PTR) as LONG_PTR);

                        UpdateDetailsDlg(hwndDlg, dap);
                    }
                    Ret = (TRUE) as INT_PTR;
                }

                _ => {}
            }
        }
    }

    Ret
}

unsafe extern "C" fn InitDevUsageActions(hwndDlg: HWND, hComboBox: HWND, dap: PDEVADVPROP_INFO) {
    let mut Index: INT;
    let mut i: UINT;
    let Actions: [UINT; 2] = [
        IDS_ENABLEDEVICE as UINT,
        IDS_DISABLEDEVICE as UINT,
    ];

    i = 0 as UINT;
    while i != (core::mem::size_of_val(&Actions) / core::mem::size_of_val(&Actions[0 as usize])) as UINT {
        /* fill in the device usage combo box */
        if LoadString(
            hDllInstance,
            Actions[i as usize],
            (*dap).szTemp.as_mut_ptr(),
            (core::mem::size_of_val(&(*dap).szTemp) / core::mem::size_of_val(&(*dap).szTemp[0 as usize])) as i32,
        ) != 0
        {
            Index = SendMessage(
                hComboBox,
                CB_ADDSTRING as UINT,
                0 as WPARAM,
                (*dap).szTemp.as_ptr() as LPARAM,
            ) as INT;
            if Index != CB_ERR as INT {
                SendMessage(
                    hComboBox,
                    CB_SETITEMDATA as UINT,
                    Index as WPARAM,
                    Actions[i as usize] as LPARAM,
                );

                match Actions[i as usize] {
                    IDS_ENABLEDEVICE => {
                        if (*dap).__bindgen_anon_1.__bindgen_anon_1.DeviceStarted() != 0 {
                            SendMessage(
                                hComboBox,
                                CB_SETCURSEL as UINT,
                                Index as WPARAM,
                                0 as LPARAM,
                            );
                        }
                    }

                    IDS_DISABLEDEVICE => {
                        if (*dap).__bindgen_anon_1.__bindgen_anon_1.DeviceStarted() == 0 {
                            SendMessage(
                                hComboBox,
                                CB_SETCURSEL as UINT,
                                Index as WPARAM,
                                0 as LPARAM,
                            );
                        }
                    }

                    _ => {}
                }
            }
        }
        i += 1;
    }
}

unsafe extern "C" fn GetSelectedUsageAction(hComboBox: HWND) -> UINT {
    let mut Index: INT;
    let mut Ret: UINT = 0;

    Index = SendMessage(hComboBox,
                             CB_GETCURSEL,
                             0,
                             0) as INT;
    if Index != CB_ERR
    {
        let iRet: INT = SendMessage(hComboBox,
                               CB_GETITEMDATA,
                               Index as WPARAM,
                               0) as INT;
        if iRet != CB_ERR
        {
            Ret = iRet as UINT;
        }
    }

    return Ret;
}

unsafe extern "C" fn ApplyGeneralSettings(hwndDlg: HWND, dap: PDEVADVPROP_INFO) -> BOOL {
    let mut Ret: BOOL = (FALSE) as BOOL;

    if (*dap).__bindgen_anon_1.__bindgen_anon_1.DeviceUsageChanged() != 0 && (*dap).__bindgen_anon_1.__bindgen_anon_1.IsAdmin() != 0 && (*dap).__bindgen_anon_1.__bindgen_anon_1.CanDisable() != 0 {
        let mut SelectedUsageAction: UINT;
        let mut NeedReboot: BOOL = (FALSE) as BOOL;

        SelectedUsageAction = GetSelectedUsageAction(GetDlgItem(hwndDlg,
                                                                (IDC_DEVUSAGE as i32)));
        match SelectedUsageAction {
            IDS_ENABLEDEVICE => {
                if (*dap).__bindgen_anon_1.__bindgen_anon_1.DeviceStarted() == 0 {
                    Ret = EnableDevice((*dap).DeviceInfoSet,
                                       core::ptr::addr_of_mut!((*dap).DeviceInfoData),
                                       (TRUE) as BOOL,
                                       0,
                                       core::ptr::addr_of_mut!(NeedReboot));
                }
            }

            IDS_DISABLEDEVICE => {
                if (*dap).__bindgen_anon_1.__bindgen_anon_1.DeviceStarted() != 0 {
                    Ret = EnableDevice((*dap).DeviceInfoSet,
                                       core::ptr::addr_of_mut!((*dap).DeviceInfoData),
                                       (FALSE) as BOOL,
                                       0,
                                       core::ptr::addr_of_mut!(NeedReboot));
                }
            }

            _ => {}
        }

        if Ret != 0 {
            if NeedReboot != 0 {
                /* make PropertySheet() return PSM_REBOOTSYSTEM */
                PropSheet_RebootSystem!(hwndDlg);
            }
        } else {
            /* FIXME - display an error message */
        }
    } else {
        Ret = ((*dap).__bindgen_anon_1.__bindgen_anon_1.DeviceUsageChanged() == 0) as BOOL;
    }

    /* disable the apply button */
    PropSheet_UnChanged!(GetParent(hwndDlg),
                        hwndDlg);
    (*dap).__bindgen_anon_1.__bindgen_anon_1.set_DeviceUsageChanged((FALSE) as _);
    return Ret;
}

unsafe extern "C" fn UpdateDevInfo(hwndDlg: HWND, dap: PDEVADVPROP_INFO, ReOpen: BOOL) {
    let mut hDevUsage: HWND = core::mem::zeroed();
    let mut hPropSheetDlg: HWND = core::mem::zeroed();
    let mut hDevProbBtn: HWND = core::mem::zeroed();
    let mut cr: CONFIGRET = core::mem::zeroed();
    let mut Status: ULONG = core::mem::zeroed();
    let mut ProblemNumber: ULONG = core::mem::zeroed();
    let mut InstallParams: SP_DEVINSTALL_PARAMS_W = core::mem::zeroed();
    let mut TroubleShootStrId: UINT = IDS_TROUBLESHOOTDEV;
    let mut bFlag: BOOL = core::mem::zeroed();
    let mut bDevActionAvailable: BOOL = (TRUE) as BOOL;
    let mut bDrvInstalled: BOOL = (FALSE) as BOOL;
    let mut iPage: DWORD = core::mem::zeroed();
    let mut DeviceInfoSet: HDEVINFO = core::ptr::null_mut();
    let mut DeviceInfoData: PSP_DEVINFO_DATA = core::ptr::null_mut();
    let mut psh: PROPSHEETHEADERW = core::mem::zeroed(); // PROPSHEETHEADER, UNICODE
    let mut nDriverPages: DWORD = 0;
    let mut RecalcPages: BOOL = (FALSE) as BOOL;

    hPropSheetDlg = GetParent(hwndDlg);

    if (*dap).__bindgen_anon_1.__bindgen_anon_1.PageInitialized() != 0 {
        /* switch to the General page */
        PropSheet_SetCurSelByID!(hPropSheetDlg, IDD_DEVICEGENERAL);

        /* remove and destroy the existing device property sheet pages */
        if !(*dap).DevPropSheets.is_null() {
            iPage = 0;
            while iPage != (*dap).nDevPropSheets {
                if !(*(*dap).DevPropSheets.add(iPage as usize)).is_null() {
                    PropSheet_RemovePage!(
                        hPropSheetDlg,
                        (-(1 as i64)) as WPARAM,
                        *(*dap).DevPropSheets.add(iPage as usize),
                    );
                    RecalcPages = (TRUE) as BOOL;
                }
                iPage += 1;
            }
        }
    }

    iPage = 0;

    if (*dap).__bindgen_anon_1.__bindgen_anon_1.FreeDevPropSheets() != 0 {
        /* don't free the array if it's the one allocated in
           DisplayDeviceAdvancedProperties */
        HeapFree(
            GetProcessHeap(),
            0,
            (*dap).DevPropSheets as LPVOID,
        );

        (*dap).__bindgen_anon_1.__bindgen_anon_1.set_FreeDevPropSheets((FALSE) as _);
    }

    (*dap).DevPropSheets = core::ptr::null_mut();
    (*dap).nDevPropSheets = 0;

    if ReOpen != 0 {
        /* create a new device info set and re-open the device */
        if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE {
            SetupDiDestroyDeviceInfoList((*dap).CurrentDeviceInfoSet);
        }

        (*dap).ParentDevInst = 0;
        (*dap).CurrentDeviceInfoSet = SetupDiCreateDeviceInfoListEx(
            core::ptr::null_mut(),
            hwndDlg,
            (*dap).lpMachineName,
            core::ptr::null_mut(),
        );

        'after: {
            if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE {
                if SetupDiOpenDeviceInfo(
                    (*dap).CurrentDeviceInfoSet,
                    (*dap).szDeviceID.as_mut_ptr(),
                    hwndDlg,
                    0,
                    core::ptr::addr_of_mut!((*dap).CurrentDeviceInfoData),
                ) != 0
                {
                    if (*dap).__bindgen_anon_1.__bindgen_anon_1.CloseDevInst() != 0 {
                        SetupDiDestroyDeviceInfoList((*dap).DeviceInfoSet);
                    }

                    (*dap).__bindgen_anon_1.__bindgen_anon_1.set_CloseDevInst((TRUE) as _);
                    (*dap).DeviceInfoSet = (*dap).CurrentDeviceInfoSet;
                    (*dap).DeviceInfoData = (*dap).CurrentDeviceInfoData;
                    (*dap).CurrentDeviceInfoSet = INVALID_HANDLE_VALUE;
                    break 'after;
                }
                /* else: goto GetParentNode (falls through to the tail below) */
            }

            /* GetParentNode: get the parent node from the initial devinst */
            CM_Get_Parent_Ex(
                core::ptr::addr_of_mut!((*dap).ParentDevInst),
                (*dap).DeviceInfoData.DevInst,
                0,
                (*dap).hMachine,
            );
        }

        if (*dap).CurrentDeviceInfoSet != INVALID_HANDLE_VALUE {
            DeviceInfoSet = (*dap).CurrentDeviceInfoSet;
            DeviceInfoData = core::ptr::addr_of_mut!((*dap).CurrentDeviceInfoData);
        } else {
            DeviceInfoSet = (*dap).DeviceInfoSet;
            DeviceInfoData = core::ptr::addr_of_mut!((*dap).DeviceInfoData);
        }
    } else {
        DeviceInfoSet = (*dap).DeviceInfoSet;
        DeviceInfoData = core::ptr::addr_of_mut!((*dap).DeviceInfoData);
    }

    (*dap).__bindgen_anon_1.__bindgen_anon_1.set_HasDriverPage((TRUE) as _);
    (*dap).__bindgen_anon_1.__bindgen_anon_1.set_HasResourcePage((TRUE) as _);
    (*dap).__bindgen_anon_1.__bindgen_anon_1.set_HasPowerPage((TRUE) as _);
    if IsDriverInstalled(
        (*DeviceInfoData).DevInst,
        (*dap).hMachine,
        core::ptr::addr_of_mut!(bDrvInstalled),
    ) != 0
        && bDrvInstalled != 0
    {
        if SetupDiCallClassInstaller(
            (if (*dap).__bindgen_anon_1.__bindgen_anon_1.ShowRemotePages() != 0 {
                DIF_ADDREMOTEPROPERTYPAGE_ADVANCED
            } else {
                DIF_ADDPROPERTYPAGE_ADVANCED
            }),
            DeviceInfoSet,
            DeviceInfoData,
        ) != 0
        {
            /* get install params */
            InstallParams.cbSize = core::mem::size_of::<SP_DEVINSTALL_PARAMS_W>() as DWORD;
            if SetupDiGetDeviceInstallParamsW(
                DeviceInfoSet,
                DeviceInfoData,
                core::ptr::addr_of_mut!(InstallParams),
            ) == 0
            {
                /* zero the flags */
                InstallParams.Flags = 0;
                InstallParams.FlagsEx = 0;
            }

            (*dap).__bindgen_anon_1.__bindgen_anon_1.set_HasDriverPage((((InstallParams.Flags & DI_DRIVERPAGE_ADDED) == 0) as BOOL) as _);
            (*dap).__bindgen_anon_1.__bindgen_anon_1.set_HasResourcePage((((InstallParams.Flags & DI_RESOURCEPAGE_ADDED) == 0) as BOOL) as _);
            (*dap).__bindgen_anon_1.__bindgen_anon_1.set_HasPowerPage((((InstallParams.FlagsEx & DI_FLAGSEX_POWERPAGE_ADDED) == 0) as BOOL) as _);
        }
    }

    /* get the device icon */
    if (*dap).hDevIcon != core::ptr::null_mut() {
        DestroyIcon((*dap).hDevIcon);
        (*dap).hDevIcon = core::ptr::null_mut();
    }
    if SetupDiLoadClassIcon(
        core::ptr::addr_of_mut!((*DeviceInfoData).ClassGuid),
        core::ptr::addr_of_mut!((*dap).hDevIcon),
        core::ptr::null_mut(),
    ) == 0
    {
        (*dap).hDevIcon = core::ptr::null_mut();
    }

    /* get the device name */
    if GetDeviceDescriptionString(
        DeviceInfoSet,
        DeviceInfoData,
        (*dap).szDevName.as_mut_ptr(),
        (core::mem::size_of_val(&(*dap).szDevName)
            / core::mem::size_of_val(&(*dap).szDevName[0])) as DWORD,
    ) != 0
    {
        PropSheet_SetTitle!(
            hPropSheetDlg,
            PSH_PROPTITLE,
            (*dap).szDevName.as_mut_ptr(),
        );
    }

    /* set the device image */
    SendDlgItemMessage(
        hwndDlg,
        (IDC_DEVICON as i32),
        STM_SETICON,
        (*dap).hDevIcon as WPARAM,
        0,
    );

    /* set the device name edit control text */
    SetDlgItemText(
        hwndDlg,
        (IDC_DEVNAME as i32),
        (*dap).szDevName.as_mut_ptr(),
    );

    /* set the device type edit control text */
    if GetDeviceTypeString(
        DeviceInfoData,
        (*dap).szTemp.as_mut_ptr(),
        (core::mem::size_of_val(&(*dap).szTemp)
            / core::mem::size_of_val(&(*dap).szTemp[0])) as DWORD,
    ) != 0
    {
        SetDlgItemText(
            hwndDlg,
            (IDC_DEVTYPE as i32),
            (*dap).szTemp.as_mut_ptr(),
        );
    }

    /* set the device manufacturer edit control text */
    if GetDeviceManufacturerString(
        DeviceInfoSet,
        DeviceInfoData,
        (*dap).szTemp.as_mut_ptr(),
        (core::mem::size_of_val(&(*dap).szTemp)
            / core::mem::size_of_val(&(*dap).szTemp[0])) as DWORD,
    ) != 0
    {
        SetDlgItemText(
            hwndDlg,
            (IDC_DEVMANUFACTURER as i32),
            (*dap).szTemp.as_mut_ptr(),
        );
    }

    /* set the device location edit control text */
    if GetDeviceLocationString(
        DeviceInfoSet,
        DeviceInfoData,
        (*dap).ParentDevInst,
        (*dap).szTemp.as_mut_ptr(),
        (core::mem::size_of_val(&(*dap).szTemp)
            / core::mem::size_of_val(&(*dap).szTemp[0])) as DWORD,
    ) != 0
    {
        SetDlgItemText(
            hwndDlg,
            (IDC_DEVLOCATION as i32),
            (*dap).szTemp.as_mut_ptr(),
        );
    }

    /* set the device status edit control text */
    if GetDeviceStatusString(
        (*DeviceInfoData).DevInst,
        (*dap).hMachine,
        (*dap).szTemp.as_mut_ptr(),
        (core::mem::size_of_val(&(*dap).szTemp)
            / core::mem::size_of_val(&(*dap).szTemp[0])) as DWORD,
    ) != 0
    {
        SetDlgItemText(
            hwndDlg,
            (IDC_DEVSTATUS as i32),
            (*dap).szTemp.as_mut_ptr(),
        );
    }

    /* set the device troubleshoot button text and disable it if necessary */
    hDevProbBtn = GetDlgItem(hwndDlg, (IDC_DEVPROBLEM as i32));
    cr = CM_Get_DevNode_Status_Ex(
        core::ptr::addr_of_mut!(Status),
        core::ptr::addr_of_mut!(ProblemNumber),
        (*DeviceInfoData).DevInst,
        0,
        (*dap).hMachine,
    );
    if cr == CR_SUCCESS && (Status & DN_HAS_PROBLEM) != 0 {
        match ProblemNumber {
            CM_PROB_DEVLOADER_FAILED => {
                /* FIXME - only if it's not a root bus devloader,
                           disable the button otherwise */
                TroubleShootStrId = IDS_UPDATEDRV;
            }

            CM_PROB_OUT_OF_MEMORY
            | CM_PROB_ENTRY_IS_WRONG_TYPE
            | CM_PROB_LACKED_ARBITRATOR
            | CM_PROB_FAILED_START
            | CM_PROB_LIAR
            | CM_PROB_UNKNOWN_RESOURCE => {
                TroubleShootStrId = IDS_UPDATEDRV;
            }

            CM_PROB_BOOT_CONFIG_CONFLICT | CM_PROB_NORMAL_CONFLICT | CM_PROB_REENUMERATION => {
                /* FIXME - Troubleshoot conflict */
            }

            CM_PROB_FAILED_FILTER | CM_PROB_REINSTALL | CM_PROB_FAILED_INSTALL => {
                TroubleShootStrId = IDS_REINSTALLDRV;
            }

            CM_PROB_DEVLOADER_NOT_FOUND => {
                /* FIXME - 4 cases:
                   1) if it's a missing system devloader:
                      - disable the button (Reinstall Driver)
                   2) if it's not a system devloader but still missing:
                      - Reinstall Driver
                   3) if it's not a system devloader but the file can be found:
                      - Update Driver
                   4) if it's a missing or empty software key
                      - Update Driver
                 */
            }

            CM_PROB_INVALID_DATA
            | CM_PROB_PARTIAL_LOG_CONF
            | CM_PROB_NO_VALID_LOG_CONF
            | CM_PROB_HARDWARE_DISABLED
            | CM_PROB_CANT_SHARE_IRQ
            | CM_PROB_TRANSLATION_FAILED
            | CM_PROB_SYSTEM_SHUTDOWN
            | CM_PROB_PHANTOM => {
                bDevActionAvailable = (FALSE) as BOOL;
            }

            CM_PROB_NOT_VERIFIED | CM_PROB_DEVICE_NOT_THERE => {
                /* FIXME - search hardware */
            }

            CM_PROB_NEED_RESTART
            | CM_PROB_WILL_BE_REMOVED
            | CM_PROB_MOVED
            | CM_PROB_TOO_EARLY
            | CM_PROB_DISABLED_SERVICE => {
                TroubleShootStrId = IDS_REBOOT;
            }

            CM_PROB_REGISTRY => {
                /* FIXME - check registry? */
            }

            CM_PROB_DISABLED => {
                /* if device was disabled by the user: */
                TroubleShootStrId = IDS_ENABLEDEV;
                /* FIXME - otherwise disable button because the device was
                           disabled by the system*/
            }

            CM_PROB_DEVLOADER_NOT_READY => {
                /* FIXME - if it's a graphics adapter:
                           - if it's a a secondary adapter and the main adapter
                             couldn't be found
                             - disable  button
                           - else
                             - Properties
                         - else
                           - Update driver
                 */
            }

            CM_PROB_FAILED_ADD => {
                TroubleShootStrId = IDS_PROPERTIES;
            }

            _ => {}
        }
    }

    if LoadString(
        hDllInstance,
        TroubleShootStrId,
        (*dap).szTemp.as_mut_ptr(),
        ((core::mem::size_of_val(&(*dap).szTemp)
            / core::mem::size_of_val(&(*dap).szTemp[0])) as DWORD) as i32,
    ) != 0
    {
        SetWindowText(hDevProbBtn, (*dap).szTemp.as_mut_ptr());
    }
    EnableWindow(
        hDevProbBtn,
        ((*dap).__bindgen_anon_1.__bindgen_anon_1.IsAdmin() != 0 && bDevActionAvailable != 0) as BOOL,
    );

    /* check if the device can be enabled/disabled */
    hDevUsage = GetDlgItem(hwndDlg, (IDC_DEVUSAGE as i32));

    (*dap).__bindgen_anon_1.__bindgen_anon_1.set_CanDisable((FALSE) as _);
    (*dap).__bindgen_anon_1.__bindgen_anon_1.set_DeviceStarted((FALSE) as _);

    if CanDisableDevice(
        (*DeviceInfoData).DevInst,
        (*dap).hMachine,
        core::ptr::addr_of_mut!(bFlag),
    ) != 0
    {
        (*dap).__bindgen_anon_1.__bindgen_anon_1.set_CanDisable((bFlag) as _);
    }

    if IsDeviceStarted(
        (*DeviceInfoData).DevInst,
        (*dap).hMachine,
        core::ptr::addr_of_mut!(bFlag),
    ) != 0
    {
        (*dap).__bindgen_anon_1.__bindgen_anon_1.set_DeviceStarted((bFlag) as _);
    }

    /* enable/disable the device usage controls */
    EnableWindow(
        GetDlgItem(hwndDlg, (IDC_DEVUSAGELABEL as i32)),
        ((*dap).__bindgen_anon_1.__bindgen_anon_1.CanDisable() != 0 && (*dap).__bindgen_anon_1.__bindgen_anon_1.IsAdmin() != 0) as BOOL,
    );
    EnableWindow(
        hDevUsage,
        ((*dap).__bindgen_anon_1.__bindgen_anon_1.CanDisable() != 0 && (*dap).__bindgen_anon_1.__bindgen_anon_1.IsAdmin() != 0) as BOOL,
    );

    /* clear the combobox */
    SendMessage(
        hDevUsage,
        CB_RESETCONTENT,
        0,
        0,
    );
    if (*dap).__bindgen_anon_1.__bindgen_anon_1.CanDisable() != 0 {
        InitDevUsageActions(hwndDlg, hDevUsage, dap);
    }

    /* find out how many new device property sheets to add.
       fake a PROPSHEETHEADER structure, we don't plan to
       call PropertySheet again!*/
    psh.dwSize = core::mem::size_of::<PROPSHEETHEADER>() as DWORD;
    psh.dwFlags = 0;
    psh.nPages = 0;

    /* get the number of device property sheets for the device */
    if SetupDiGetClassDevPropertySheets(
        DeviceInfoSet,
        DeviceInfoData,
        core::ptr::addr_of_mut!(psh),
        0,
        core::ptr::addr_of_mut!(nDriverPages),
        (*dap).PropertySheetType,
    ) == 0
        && nDriverPages != 0
        && GetLastError() == ERROR_INSUFFICIENT_BUFFER
    {
        (*dap).nDevPropSheets += nDriverPages;
    } else {
        nDriverPages = 0;
    }

    (*dap).pResourceList = GetResourceList((*dap).szDeviceID.as_mut_ptr());

    /* include the driver page */
    if (*dap).__bindgen_anon_1.__bindgen_anon_1.HasDriverPage() != 0 {
        (*dap).nDevPropSheets += 1;
    }

    /* include the details page */
    if (*dap).__bindgen_anon_1.__bindgen_anon_1.Extended() != 0 {
        (*dap).nDevPropSheets += 1;
    }

    if (*dap).__bindgen_anon_1.__bindgen_anon_1.HasResourcePage() != 0 && !(*dap).pResourceList.is_null() {
        (*dap).nDevPropSheets += 1;
    }

    /* add the device property sheets */
    if (*dap).nDevPropSheets != 0 {
        (*dap).DevPropSheets = HeapAlloc(
            GetProcessHeap(),
            HEAP_ZERO_MEMORY,
            (((*dap).nDevPropSheets as usize)
                * core::mem::size_of::<HPROPSHEETPAGE>()) as SIZE_T,
        ) as *mut HPROPSHEETPAGE;
        if !(*dap).DevPropSheets.is_null() {
            if nDriverPages != 0 {
                psh.__bindgen_anon_3.phpage = (*dap).DevPropSheets;

                /* query the device property sheet pages to add */
                if SetupDiGetClassDevPropertySheets(
                    DeviceInfoSet,
                    DeviceInfoData,
                    core::ptr::addr_of_mut!(psh),
                    (*dap).nDevPropSheets,
                    core::ptr::null_mut(),
                    (*dap).PropertySheetType,
                ) != 0
                {
                    /* add the property sheets */
                    iPage = 0;
                    while iPage < nDriverPages {
                        if PropSheet_AddPage!(
                            hPropSheetDlg,
                            *(*dap).DevPropSheets.add(iPage as usize),
                        ) != 0
                        {
                            RecalcPages = (TRUE) as BOOL;
                        }
                        iPage += 1;
                    }

                    (*dap).__bindgen_anon_1.__bindgen_anon_1.set_FreeDevPropSheets((TRUE) as _);
                } else {
                    /* cleanup, we were unable to get the device property sheets */
                    iPage = nDriverPages;
                    (*dap).nDevPropSheets -= nDriverPages;
                    nDriverPages = 0;
                }
            } else {
                iPage = 0;
            }

            /* add the driver page if necessary */
            if (*dap).__bindgen_anon_1.__bindgen_anon_1.HasDriverPage() != 0 {
                let mut pspDriver: PROPSHEETPAGE = core::mem::zeroed();
                pspDriver.dwSize = core::mem::size_of::<PROPSHEETPAGE>() as DWORD;
                pspDriver.dwFlags = PSP_DEFAULT;
                pspDriver.hInstance = hDllInstance;
                pspDriver.__bindgen_anon_1.pszTemplate = MAKEINTRESOURCE!(IDD_DEVICEDRIVER) as LPCWSTR;
                pspDriver.pfnDlgProc = Some(AdvProcDriverDlgProc);
                pspDriver.lParam = dap as LPARAM;
                *(*dap).DevPropSheets.add(iPage as usize) =
                    (((*dap).pCreatePropertySheetPageW).unwrap_unchecked())(core::ptr::addr_of_mut!(pspDriver));
                if *(*dap).DevPropSheets.add(iPage as usize) != core::ptr::null_mut() {
                    if PropSheet_AddPage!(
                        hPropSheetDlg,
                        *(*dap).DevPropSheets.add(iPage as usize),
                    ) != 0
                    {
                        iPage += 1;
                        RecalcPages = (TRUE) as BOOL;
                    } else {
                        (((*dap).pDestroyPropertySheetPage).unwrap_unchecked())(
                            *(*dap).DevPropSheets.add(iPage as usize),
                        );
                        *(*dap).DevPropSheets.add(iPage as usize) = core::ptr::null_mut();
                    }
                }
            }

            if (*dap).__bindgen_anon_1.__bindgen_anon_1.Extended() != 0 {
                /* Add the details page */
                let mut pspDetails: PROPSHEETPAGE = core::mem::zeroed();
                pspDetails.dwSize = core::mem::size_of::<PROPSHEETPAGE>() as DWORD;
                pspDetails.dwFlags = PSP_DEFAULT;
                pspDetails.hInstance = hDllInstance;
                pspDetails.__bindgen_anon_1.pszTemplate = MAKEINTRESOURCE!(IDD_DEVICEDETAILS) as LPCWSTR;
                pspDetails.pfnDlgProc = Some(AdvProcDetailsDlgProc);
                pspDetails.lParam = dap as LPARAM;
                *(*dap).DevPropSheets.add(iPage as usize) =
                    (((*dap).pCreatePropertySheetPageW).unwrap_unchecked())(core::ptr::addr_of_mut!(pspDetails));
                if *(*dap).DevPropSheets.add(iPage as usize) != core::ptr::null_mut() {
                    if PropSheet_AddPage!(
                        hPropSheetDlg,
                        *(*dap).DevPropSheets.add(iPage as usize),
                    ) != 0
                    {
                        iPage += 1;
                        RecalcPages = (TRUE) as BOOL;
                    } else {
                        (((*dap).pDestroyPropertySheetPage).unwrap_unchecked())(
                            *(*dap).DevPropSheets.add(iPage as usize),
                        );
                        *(*dap).DevPropSheets.add(iPage as usize) = core::ptr::null_mut();
                    }
                }
            }

            if (*dap).__bindgen_anon_1.__bindgen_anon_1.HasResourcePage() != 0 && !(*dap).pResourceList.is_null() {
                let mut pspDriver: PROPSHEETPAGE = core::mem::zeroed();
                pspDriver.dwSize = core::mem::size_of::<PROPSHEETPAGE>() as DWORD;
                pspDriver.dwFlags = PSP_DEFAULT;
                pspDriver.hInstance = hDllInstance;
                pspDriver.__bindgen_anon_1.pszTemplate = MAKEINTRESOURCE!(IDD_DEVICERESOURCES) as LPCWSTR;
                pspDriver.pfnDlgProc = Some(ResourcesProcDriverDlgProc);
                pspDriver.lParam = dap as LPARAM;
                *(*dap).DevPropSheets.add(iPage as usize) =
                    (((*dap).pCreatePropertySheetPageW).unwrap_unchecked())(core::ptr::addr_of_mut!(pspDriver));
                if *(*dap).DevPropSheets.add(iPage as usize) != core::ptr::null_mut() {
                    if PropSheet_AddPage!(
                        hPropSheetDlg,
                        *(*dap).DevPropSheets.add(iPage as usize),
                    ) != 0
                    {
                        iPage += 1;
                        RecalcPages = (TRUE) as BOOL;
                    } else {
                        (((*dap).pDestroyPropertySheetPage).unwrap_unchecked())(
                            *(*dap).DevPropSheets.add(iPage as usize),
                        );
                        *(*dap).DevPropSheets.add(iPage as usize) = core::ptr::null_mut();
                    }
                }
            }
            /* FIXME: Add the power page */
        } else {
            (*dap).nDevPropSheets = 0;
        }
    }

    if RecalcPages != 0 {
        PropSheet_RecalcPageSizes!(hPropSheetDlg);
    }

    /* finally, disable the apply button */
    PropSheet_UnChanged!(hPropSheetDlg, hwndDlg);
    (*dap).__bindgen_anon_1.__bindgen_anon_1.set_DeviceUsageChanged((FALSE) as _);
}

unsafe extern "system" fn DlgParentSubWndProc(hwnd: HWND, uMsg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT {
    let mut dap: PDEVADVPROP_INFO;

    dap = GetProp(hwnd, CPP_COM_WSTR_166CE3E467E6.as_ptr()) as PDEVADVPROP_INFO;
    if !dap.is_null() {
        if uMsg == WM_DEVICECHANGE && (IsWindowVisible((*dap).hWndGeneralPage) == 0) {
            SendMessage(
                (*dap).hWndGeneralPage,
                WM_DEVICECHANGE,
                wParam,
                lParam,
            );
        }

        /* pass the message the the old window proc */
        return CallWindowProc(
            (*dap).ParentOldWndProc,
            hwnd,
            uMsg,
            wParam,
            lParam,
        );
    } else {
        /* this is not a good idea if the subclassed window was an ansi
           window, but we failed finding out the previous window proc
           so we can't use CallWindowProc. This should rarely - if ever -
           happen. */

        return DefWindowProc(hwnd, uMsg, wParam, lParam);
    }
}

unsafe extern "system" fn AdvPropGeneralDlgProc(
    hwndDlg: HWND,
    uMsg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> INT_PTR {
    let mut dap: PDEVADVPROP_INFO;
    let mut Ret: INT_PTR = (FALSE) as INT_PTR;

    dap = GetWindowLongPtr(hwndDlg, DWLP_USER) as usize as PDEVADVPROP_INFO;

    if !dap.is_null() || uMsg == WM_INITDIALOG {
        match uMsg {
            WM_COMMAND => {
                match (LOWORD!(wParam)) as u32 {
                    IDC_DEVUSAGE => {
                        if HIWORD!(wParam) == (CBN_SELCHANGE as u16) {
                            PropSheet_Changed!(GetParent(hwndDlg), hwndDlg);
                            (*dap).__bindgen_anon_1.__bindgen_anon_1.set_DeviceUsageChanged((TRUE) as _);
                        }
                        // break;
                    }

                    IDC_DEVPROBLEM => {
                        if (((*dap).__bindgen_anon_1.__bindgen_anon_1.IsAdmin()) != 0) {
                            /* display the device problem wizard */
                            ShowDeviceProblemWizard(
                                hwndDlg,
                                (*dap).DeviceInfoSet,
                                &mut (*dap).DeviceInfoData,
                                (*dap).hMachine,
                            );
                        }
                        // break;
                    }
                    _ => {}
                }
                // break;
            }

            WM_NOTIFY => {
                let hdr: *mut NMHDR = lParam as usize as *mut NMHDR;
                match ((*hdr).code) as i32 {
                    PSN_APPLY => {
                        ApplyGeneralSettings(hwndDlg, dap);
                        // break;
                    }
                    _ => {}
                }
                // break;
            }

            WM_INITDIALOG => {
                dap = (*(lParam as usize as LPPROPSHEETPAGE)).lParam as usize as PDEVADVPROP_INFO;
                if !dap.is_null() {
                    let hWndParent: HWND;

                    (*dap).hWndGeneralPage = hwndDlg;

                    SetWindowLongPtr(hwndDlg, DWLP_USER, (dap as usize as DWORD_PTR) as LONG_PTR);

                    /* subclass the parent window to always receive
                       WM_DEVICECHANGE messages */
                    hWndParent = GetParent(hwndDlg);
                    if !hWndParent.is_null() {
                        /* subclass the parent window. This is not safe
                           if the parent window belongs to another thread! */
                        // (WNDPROC) of the previous proc's bits: Option<fn> is null-niched.
                        (*dap).ParentOldWndProc = core::mem::transmute::<LONG_PTR, WNDPROC>(SetWindowLongPtr(
                            hWndParent,
                            GWLP_WNDPROC,
                            DlgParentSubWndProc as usize as LONG_PTR,
                        ));

                        if !(*dap).ParentOldWndProc.is_none()
                            && SetProp(
                                hWndParent,
                                CPP_COM_WSTR_166CE3E467E6.as_ptr(),
                                dap as usize as HANDLE,
                            ) != 0
                        {
                            (*dap).hWndParent = hWndParent;
                        }
                    }

                    /* do not call UpdateDevInfo directly in here because it modifies
                       the pages of the property sheet! */
                    PostMessage(
                        hwndDlg,
                        PM_INITIALIZE,
                        0,
                        0,
                    );
                }
                Ret = (TRUE) as INT_PTR;
                // break;
            }

            WM_DEVICECHANGE => {
                /* FIXME - don't call UpdateDevInfo for all events */
                UpdateDevInfo(hwndDlg, dap, (TRUE) as BOOL);
                Ret = (TRUE) as INT_PTR;
                // break;
            }

            PM_INITIALIZE => {
                UpdateDevInfo(hwndDlg, dap, (FALSE) as BOOL);
                (*dap).__bindgen_anon_1.__bindgen_anon_1.set_PageInitialized((TRUE) as _);
                // break;
            }

            WM_DESTROY => {
                /* restore the old window proc of the subclassed parent window */
                if !(*dap).hWndParent.is_null() && !(*dap).ParentOldWndProc.is_none() {
                    if SetWindowLongPtr(
                        (*dap).hWndParent,
                        GWLP_WNDPROC,
                        ((*dap).ParentOldWndProc).map_or(0, |f| f as usize) as usize as LONG_PTR,
                    ) == DlgParentSubWndProc as usize as LONG_PTR
                    {
                        RemoveProp(
                            (*dap).hWndParent,
                            CPP_COM_WSTR_166CE3E467E6.as_ptr(),
                        );
                    }
                }
                // break;
            }
            _ => {}
        }
    }

    Ret
}
#[no_mangle]
pub unsafe extern "C" fn DisplayDeviceAdvancedProperties(hWndParent: HWND, lpDeviceID: LPCWSTR, DeviceInfoSet: HDEVINFO, DeviceInfoData: PSP_DEVINFO_DATA, hComCtl32: HINSTANCE, lpMachineName: LPCWSTR, dwFlags: DWORD) -> INT_PTR {
    let mut psh: PROPSHEETHEADER = core::mem::zeroed();
    let mut pspGeneral: PROPSHEETPAGE = core::mem::zeroed();
    let mut pPropertySheetW: PPROPERTYSHEETW;
    let mut pCreatePropertySheetPageW: PCREATEPROPERTYSHEETPAGEW;
    let mut pDestroyPropertySheetPage: PDESTROYPROPERTYSHEETPAGE;
    let mut DevAdvPropInfo: PDEVADVPROP_INFO = core::ptr::null_mut();
    let mut hMachine: HMACHINE = core::ptr::null_mut();
    let mut DevIdSize: DWORD = 0 as DWORD;
    let mut Ret: INT_PTR = -(1 as INT_PTR);

    /* we don't want to statically link against comctl32, so find the
       functions we need dynamically */
    pPropertySheetW =
        core::mem::transmute(GetProcAddress(hComCtl32,
                                        b"PropertySheetW\0".as_ptr() as *const i8));
    pCreatePropertySheetPageW =
        core::mem::transmute(GetProcAddress(hComCtl32,
                                                  b"CreatePropertySheetPageW\0".as_ptr() as *const i8));
    pDestroyPropertySheetPage =
        core::mem::transmute(GetProcAddress(hComCtl32,
                                                  b"DestroyPropertySheetPage\0".as_ptr() as *const i8));
    if pPropertySheetW.is_none() ||
        pCreatePropertySheetPageW.is_none() ||
        pDestroyPropertySheetPage.is_none()
    {
        return -(1 as INT_PTR);
    }

    if lpDeviceID.is_null() {
        /* find out how much size is needed for the device id */
        if SetupDiGetDeviceInstanceId(DeviceInfoSet,
                                       DeviceInfoData,
                                       core::ptr::null_mut(),
                                       0 as DWORD,
                                       core::ptr::addr_of_mut!(DevIdSize)) != 0
        {
            return -(1 as INT_PTR);
        }

        if GetLastError() != ERROR_INSUFFICIENT_BUFFER as DWORD
        {
            return -(1 as INT_PTR);
        }
    }
    else
    {
        DevIdSize = (wcslen(lpDeviceID) as DWORD) + (1 as DWORD);
    }

    if !lpMachineName.is_null() && *lpMachineName.add(0 as usize) != 0x0000u16
    {
        let cr: CONFIGRET = CM_Connect_Machine(lpMachineName,
                                          core::ptr::addr_of_mut!(hMachine));
        if cr != CR_SUCCESS as CONFIGRET
        {
            return -(1 as INT_PTR);
        }
    }

    /* create the internal structure associated with the "General",
       "Driver", ... pages */
    'after_setup: {
        'setup: {
            DevAdvPropInfo = HeapAlloc(GetProcessHeap(),
                                                 HEAP_ZERO_MEMORY as DWORD,
                                                 (core::mem::offset_of!(DEVADVPROP_INFO, szDeviceID) +
                                                     ((DevIdSize as usize) * core::mem::size_of::<WCHAR>())) as SIZE_T) as PDEVADVPROP_INFO;
            if DevAdvPropInfo.is_null()
            {
                SetLastError(ERROR_NOT_ENOUGH_MEMORY as DWORD);
                break 'setup;
            }

            if lpDeviceID.is_null()
            {
                /* read the device instance id */
                if SetupDiGetDeviceInstanceId(DeviceInfoSet,
                                        DeviceInfoData,
                                        core::ptr::addr_of_mut!((*DevAdvPropInfo).szDeviceID) as *mut u16,
                                        DevIdSize,
                                        core::ptr::null_mut()) == 0
                {
                    break 'setup;
                }
            }
            else
            {
                /* copy the device instance id supplied by the caller */
                wcscpy(core::ptr::addr_of_mut!((*DevAdvPropInfo).szDeviceID) as *mut u16,
                       lpDeviceID);
            }

            (*DevAdvPropInfo).DeviceInfoSet = DeviceInfoSet;
            (*DevAdvPropInfo).DeviceInfoData = *DeviceInfoData;
            (*DevAdvPropInfo).CurrentDeviceInfoSet = INVALID_HANDLE_VALUE as HDEVINFO;
            (*DevAdvPropInfo).CurrentDeviceInfoData.cbSize = core::mem::size_of::<SP_DEVINFO_DATA>() as DWORD;

            (*DevAdvPropInfo).__bindgen_anon_1.__bindgen_anon_1.set_ShowRemotePages(((!lpMachineName.is_null() && *lpMachineName.add(0 as usize) != 0x0000u16) as BOOL) as _);
            (*DevAdvPropInfo).hMachine = hMachine;
            (*DevAdvPropInfo).lpMachineName = lpMachineName;
            (*DevAdvPropInfo).szDevName[0 as usize] = 0x0000u16;
            (*DevAdvPropInfo).hComCtl32 = hComCtl32;
            (*DevAdvPropInfo).pCreatePropertySheetPageW = pCreatePropertySheetPageW;
            (*DevAdvPropInfo).pDestroyPropertySheetPage = pDestroyPropertySheetPage;

            (*DevAdvPropInfo).__bindgen_anon_1.__bindgen_anon_1.set_IsAdmin((TRUE as BOOL) as _);// IsUserAdmin();
            (*DevAdvPropInfo).__bindgen_anon_1.__bindgen_anon_1.set_DoDefaultDevAction((((dwFlags & (DPF_DEVICE_STATUS_ACTION as DWORD)) != (0 as DWORD)) as BOOL) as _);
            (*DevAdvPropInfo).__bindgen_anon_1.__bindgen_anon_1.set_Extended((((dwFlags & (DPF_EXTENDED as DWORD)) != (0 as DWORD)) as BOOL) as _);

            psh.dwSize = core::mem::size_of::<PROPSHEETHEADER>() as DWORD;
            psh.dwFlags = (PSH_PROPTITLE | PSH_NOAPPLYNOW) as DWORD;
            psh.hwndParent = hWndParent;
            psh.pszCaption = core::ptr::addr_of_mut!((*DevAdvPropInfo).szDevName) as *mut u16 as _;

            (*DevAdvPropInfo).PropertySheetType = if (*DevAdvPropInfo).__bindgen_anon_1.__bindgen_anon_1.ShowRemotePages() != 0 {
                DIGCDP_FLAG_REMOTE_ADVANCED as _
            } else {
                DIGCDP_FLAG_ADVANCED as _
            };

            psh.__bindgen_anon_3.phpage = HeapAlloc(GetProcessHeap(),
                                             HEAP_ZERO_MEMORY as DWORD,
                                             ((1 as usize) * core::mem::size_of::<HPROPSHEETPAGE>()) as SIZE_T) as *mut HPROPSHEETPAGE;
            if psh.__bindgen_anon_3.phpage.is_null()
            {
                break 'setup;
            }

            /* add the "General" property sheet */
            pspGeneral.dwSize = core::mem::size_of::<PROPSHEETPAGE>() as DWORD;
            pspGeneral.dwFlags = PSP_DEFAULT as DWORD;
            pspGeneral.hInstance = hDllInstance;
            pspGeneral.__bindgen_anon_1.pszTemplate = MAKEINTRESOURCE!(IDD_DEVICEGENERAL) as _;
            pspGeneral.pfnDlgProc = Some(AdvPropGeneralDlgProc);
            pspGeneral.lParam = DevAdvPropInfo as LPARAM;
            *psh.__bindgen_anon_3.phpage.add(psh.nPages as usize) = (pCreatePropertySheetPageW.unwrap_unchecked())(core::ptr::addr_of_mut!(pspGeneral));
            if !(*psh.__bindgen_anon_3.phpage.add(psh.nPages as usize)).is_null()
            {
                psh.nPages += 1;
            }

            (*DevAdvPropInfo).nDevPropSheets = psh.nPages;

            if psh.nPages != 0 as UINT
            {
                Ret = (pPropertySheetW.unwrap_unchecked())(core::ptr::addr_of_mut!(psh));

                /* NOTE: no need to destroy the property sheets anymore! */
                break 'after_setup;
            }
        }

        /* Cleanup: */
        /* in case of failure the property sheets must be destroyed */
        {
            let mut i: UINT = 0;
            if !psh.__bindgen_anon_3.phpage.is_null()
            {
                i = 0 as UINT;
                while i < psh.nPages
                {
                    if !(*psh.__bindgen_anon_3.phpage.add(i as usize)).is_null()
                    {
                        (pDestroyPropertySheetPage.unwrap_unchecked())(*psh.__bindgen_anon_3.phpage.add(i as usize));
                    }
                    i += 1;
                }
            }
        }
    }

    if Ret != 1 as INT_PTR
    {
        let mut DeviceInstallParams: SP_DEVINSTALL_PARAMS_W = core::mem::zeroed();

        DeviceInstallParams.cbSize = core::mem::size_of::<SP_DEVINSTALL_PARAMS_W>() as DWORD;
        if SetupDiGetDeviceInstallParamsW(DeviceInfoSet,
                                           DeviceInfoData,
                                           core::ptr::addr_of_mut!(DeviceInstallParams)) != 0
        {
            let mut PropChangeParams: SP_PROPCHANGE_PARAMS = core::mem::zeroed();
            PropChangeParams.ClassInstallHeader.cbSize = core::mem::size_of::<SP_CLASSINSTALL_HEADER>() as DWORD;
            PropChangeParams.ClassInstallHeader.InstallFunction = DIF_PROPERTYCHANGE as _;
            PropChangeParams.Scope = DICS_FLAG_GLOBAL as _;
            PropChangeParams.StateChange = DICS_PROPCHANGE as _;

            SetupDiSetClassInstallParamsW(DeviceInfoSet,
                                          DeviceInfoData,
                                          core::ptr::addr_of_mut!(PropChangeParams) as PSP_CLASSINSTALL_HEADER,
                                          core::mem::size_of::<SP_PROPCHANGE_PARAMS>() as DWORD);

            SetupDiCallClassInstaller(DIF_PROPERTYCHANGE as DWORD,
                                      DeviceInfoSet,
                                      DeviceInfoData);

            DeviceInstallParams.FlagsEx &= !(DI_FLAGSEX_PROPCHANGE_PENDING as DWORD);
            SetupDiSetDeviceInstallParamsW(DeviceInfoSet,
                                           DeviceInfoData,
                                           core::ptr::addr_of_mut!(DeviceInstallParams));
        }
    }

    if !DevAdvPropInfo.is_null()
    {
        if (*DevAdvPropInfo).__bindgen_anon_1.__bindgen_anon_1.FreeDevPropSheets() != 0
        {
            /* don't free the array if it's the one allocated in
               DisplayDeviceAdvancedProperties */
            HeapFree(GetProcessHeap(),
                     0 as DWORD,
                     (*DevAdvPropInfo).DevPropSheets as _);
        }

        if (*DevAdvPropInfo).__bindgen_anon_1.__bindgen_anon_1.CloseDevInst() != 0
        {
            /* close the device info set in case a new one was created */
            SetupDiDestroyDeviceInfoList((*DevAdvPropInfo).DeviceInfoSet);
        }

        if (*DevAdvPropInfo).CurrentDeviceInfoSet != (INVALID_HANDLE_VALUE as HDEVINFO)
        {
            SetupDiDestroyDeviceInfoList((*DevAdvPropInfo).CurrentDeviceInfoSet);
        }

        if !(*DevAdvPropInfo).hDevIcon.is_null()
        {
            DestroyIcon((*DevAdvPropInfo).hDevIcon);
        }

        if !(*DevAdvPropInfo).pResourceList.is_null()
            { HeapFree(GetProcessHeap(), 0 as DWORD, (*DevAdvPropInfo).pResourceList as _); }

        HeapFree(GetProcessHeap(),
                 0 as DWORD,
                 DevAdvPropInfo as LPVOID);
    }

    if !psh.__bindgen_anon_3.phpage.is_null()
    {
        HeapFree(GetProcessHeap(),
                 0 as DWORD,
                 psh.__bindgen_anon_3.phpage as LPVOID);
    }

    if !hMachine.is_null()
    {
        CM_Disconnect_Machine(hMachine);
    }

    return Ret;
}

impl CM_Power_Data_s {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
