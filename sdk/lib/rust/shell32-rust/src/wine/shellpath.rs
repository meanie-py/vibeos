use crate::prelude::*;
use crate::shell32::shlexec::PathProcessCommandW;
use crate::shell32::shlfileop::SHCreateDirectory;
use crate::shell32::shlfileop::SHCreateDirectoryExW;
use crate::shell_item::SHCreateItemFromIDList;
use crate::shellutils::SHELL_OsIsUnicode;
use crate::shell32::shlfileop::SHFileOperationW;
use crate::wine::pidl::SHILCreateFromPathW;
use crate::win32::_GUID;
use crate::wine::pidl::_ILCreateBitBucket;
use crate::wine::pidl::_ILCreateControlPanel;
use crate::wine::pidl::_ILCreateIExplore;
use crate::wine::pidl::_ILCreateMyComputer;
use crate::wine::pidl::_ILCreateMyDocuments;
use crate::wine::pidl::_ILCreateNetwork;
use crate::wine::pidl::_ILCreatePrinters;
use crate::drv_def_ext::size_t;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_002A542757EB: [WCHAR; 9] = [0x002E, 0x0044, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0000];
pub static CPP_COM_WSTR_04D010F54E3B: [WCHAR; 4] = [0x0070, 0x0069, 0x0066, 0x0000];
pub static CPP_COM_WSTR_0E62386D46C3: [WCHAR; 18] = [0x0043, 0x0061, 0x006C, 0x006C, 0x0046, 0x006F, 0x0072, 0x0041, 0x0074, 0x0074, 0x0072, 0x0069, 0x0062, 0x0075, 0x0074, 0x0065, 0x0073, 0x0000];
pub static CPP_COM_WSTR_14768D17992A: [WCHAR; 13] = [0x0075, 0x0073, 0x0065, 0x0072, 0x0073, 0x005C, 0x0050, 0x0075, 0x0062, 0x006C, 0x0069, 0x0063, 0x0000];
pub static CPP_COM_WSTR_14FB66B8C8D5: [WCHAR; 20] = [0x0048, 0x0069, 0x0064, 0x0065, 0x0041, 0x0073, 0x0044, 0x0065, 0x006C, 0x0065, 0x0074, 0x0065, 0x0050, 0x0065, 0x0072, 0x0055, 0x0073, 0x0065, 0x0072, 0x0000];
pub static CPP_COM_WSTR_2351DD75AB06: [WCHAR; 12] = [0x0050, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0044, 0x0061, 0x0074, 0x0061, 0x0000];
pub static CPP_COM_WSTR_260407930D4E: [WCHAR; 14] = [0x0025, 0x0055, 0x0053, 0x0045, 0x0052, 0x0050, 0x0052, 0x004F, 0x0046, 0x0049, 0x004C, 0x0045, 0x0025, 0x0000];
pub static CPP_COM_WSTR_3AC0AD5FE540: [WCHAR; 15] = [0x0043, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0020, 0x0041, 0x0070, 0x0070, 0x0044, 0x0061, 0x0074, 0x0061, 0x0000];
pub static CPP_COM_WSTR_3EE663E8032E: [WCHAR; 16] = [0x0057, 0x0061, 0x006E, 0x0074, 0x0073, 0x0046, 0x004F, 0x0052, 0x0050, 0x0041, 0x0052, 0x0053, 0x0049, 0x004E, 0x0047, 0x0000];
pub static CPP_COM_WSTR_41D1830397BA: [WCHAR; 39] = [0x0025, 0x0025, 0x0053, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0052, 0x006F, 0x006F, 0x0074, 0x0025, 0x0025, 0x005C, 0x0073, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0033, 0x0032, 0x005C, 0x0073, 0x0068, 0x0065, 0x006C, 0x006C, 0x0033, 0x0032, 0x002E, 0x0064, 0x006C, 0x006C, 0x002C, 0x0025, 0x0064, 0x0000];
pub static CPP_COM_WSTR_513F64517CF6: [WCHAR; 4] = [0x0063, 0x006F, 0x006D, 0x0000];
pub static CPP_COM_WSTR_541F25A6852B: [WCHAR; 10] = [0x0025, 0x0073, 0x0020, 0x0028, 0x0025, 0x0064, 0x0029, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_59510E79AF41: [WCHAR; 13] = [0x0052, 0x0065, 0x006C, 0x0061, 0x0074, 0x0069, 0x0076, 0x0065, 0x0050, 0x0061, 0x0074, 0x0068, 0x0000];
pub static CPP_COM_WSTR_5A617BEA70D1: [WCHAR; 57] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x004E, 0x0054, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0050, 0x0072, 0x006F, 0x0066, 0x0069, 0x006C, 0x0065, 0x004C, 0x0069, 0x0073, 0x0074, 0x0000];
pub static CPP_COM_WSTR_68E28D3C53FC: [WCHAR; 42] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000];
pub static CPP_COM_WSTR_68F359084C92: [WCHAR; 4] = [0x0043, 0x003A, 0x005C, 0x0000];
pub static CPP_COM_WSTR_6E342AB1A0F1: [WCHAR; 7] = [0x0043, 0x004C, 0x0053, 0x0049, 0x0044, 0x005C, 0x0000];
pub static CPP_COM_WSTR_6FF0E4FE7B77: [WCHAR; 70] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0044, 0x0065, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0069, 0x006F, 0x006E, 0x0073, 0x0000];
pub static CPP_COM_WSTR_76E480513E2C: [WCHAR; 5] = [0x004E, 0x0061, 0x006D, 0x0065, 0x0000];
pub static CPP_COM_WSTR_8406A3482019: [WCHAR; 16] = [0x0057, 0x0061, 0x006E, 0x0074, 0x0073, 0x0046, 0x004F, 0x0052, 0x0044, 0x0049, 0x0053, 0x0050, 0x004C, 0x0041, 0x0059, 0x0000];
pub static CPP_COM_WSTR_85531D0A5BB0: [WCHAR; 70] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x0055, 0x0073, 0x0065, 0x0072, 0x0020, 0x0053, 0x0068, 0x0065, 0x006C, 0x006C, 0x0020, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0073, 0x0000];
pub static CPP_COM_WSTR_87634FBD69A7: [WCHAR; 18] = [0x0050, 0x0072, 0x006F, 0x0066, 0x0069, 0x006C, 0x0065, 0x0073, 0x0044, 0x0069, 0x0072, 0x0065, 0x0063, 0x0074, 0x006F, 0x0072, 0x0079, 0x0000];
pub static CPP_COM_WSTR_89DE3A7E73BD: [WCHAR; 6] = [0x0075, 0x0073, 0x0065, 0x0072, 0x0073, 0x0000];
pub static CPP_COM_WSTR_91C9DC2992DB: [WCHAR; 3] = [0x005C, 0x002A, 0x0000];
pub static CPP_COM_WSTR_926483D22C70: [WCHAR; 6] = [0x0020, 0x0028, 0x0025, 0x0064, 0x0029, 0x0000];
pub static CPP_COM_WSTR_932FF3CCC020: [WCHAR; 16] = [0x002E, 0x0053, 0x0068, 0x0065, 0x006C, 0x006C, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x0049, 0x006E, 0x0066, 0x006F, 0x0000];
pub static CPP_COM_WSTR_96A296D224F2: [WCHAR; 1] = [0x0000];
pub static CPP_COM_WSTR_98EFE60258BE: [WCHAR; 12] = [0x0050, 0x0061, 0x0072, 0x0073, 0x0069, 0x006E, 0x0067, 0x004E, 0x0061, 0x006D, 0x0065, 0x0000];
pub static CPP_COM_WSTR_9E75AAFB528D: [WCHAR; 4] = [0x0063, 0x006D, 0x0064, 0x0000];
pub static CPP_COM_WSTR_A38E93E48CB3: [WCHAR; 11] = [0x0041, 0x0074, 0x0074, 0x0072, 0x0069, 0x0062, 0x0075, 0x0074, 0x0065, 0x0073, 0x0000];
pub static CPP_COM_WSTR_A3CFA861971B: [WCHAR; 13] = [0x0050, 0x0061, 0x0072, 0x0065, 0x006E, 0x0074, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000];
pub static CPP_COM_WSTR_A4F6AF99219B: [WCHAR; 13] = [0x005C, 0x0053, 0x0068, 0x0065, 0x006C, 0x006C, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000];
pub static CPP_COM_WSTR_A5DBFDEBD401: [WCHAR; 12] = [0x0064, 0x0065, 0x0073, 0x006B, 0x0074, 0x006F, 0x0070, 0x002E, 0x0069, 0x006E, 0x0069, 0x0000];
pub static CPP_COM_WSTR_A9EDBA2FC474: [WCHAR; 3] = [0x0025, 0x0064, 0x0000];
pub static CPP_COM_WSTR_B02354C654AE: [WCHAR; 7] = [0x0050, 0x0075, 0x0062, 0x006C, 0x0069, 0x0063, 0x0000];
pub static CPP_COM_WSTR_B7FC02907B1F: [WCHAR; 2] = [0x005C, 0x0000];
pub static CPP_COM_WSTR_CEB0A5D5C5C2: [WCHAR; 71] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0044, 0x0065, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0069, 0x006F, 0x006E, 0x0073, 0x005C, 0x0000];
pub static CPP_COM_WSTR_D1B3DE064948: [WCHAR; 14] = [0x0025, 0x0050, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0044, 0x0061, 0x0074, 0x0061, 0x0025, 0x0000];
pub static CPP_COM_WSTR_D5B988E0271D: [WCHAR; 4] = [0x0065, 0x0078, 0x0065, 0x0000];
pub static CPP_COM_WSTR_D768EFB399CC: [WCHAR; 65] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x0053, 0x0068, 0x0065, 0x006C, 0x006C, 0x0020, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0073, 0x0000];
pub static CPP_COM_WSTR_E9AA06EC8064: [WCHAR; 14] = [0x0025, 0x0053, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0044, 0x0072, 0x0069, 0x0076, 0x0065, 0x0025, 0x0000];
pub static CPP_COM_WSTR_ED0198A1E2B6: [WCHAR; 4] = [0x0073, 0x0063, 0x0066, 0x0000];
pub static CPP_COM_WSTR_F1C8EC2A259C: [WCHAR; 4] = [0x0073, 0x0063, 0x0072, 0x0000];
pub static CPP_COM_WSTR_F1D925D4029C: [WCHAR; 18] = [0x0025, 0x0041, 0x004C, 0x004C, 0x0055, 0x0053, 0x0045, 0x0052, 0x0053, 0x0050, 0x0052, 0x004F, 0x0046, 0x0049, 0x004C, 0x0045, 0x0025, 0x0000];
pub static CPP_COM_WSTR_F7C0A11AA10F: [WCHAR; 13] = [0x0049, 0x0063, 0x006F, 0x006E, 0x0052, 0x0065, 0x0073, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0000];
pub static CPP_COM_WSTR_F7F7FC361077: [WCHAR; 9] = [0x0043, 0x0061, 0x0074, 0x0065, 0x0067, 0x006F, 0x0072, 0x0079, 0x0000];
pub static CPP_COM_WSTR_FA5006293513: [WCHAR; 4] = [0x0062, 0x0061, 0x0074, 0x0000];
pub static CPP_COM_WSTR_FB1BA12A9AF9: [WCHAR; 9] = [0x0025, 0x0050, 0x0055, 0x0042, 0x004C, 0x0049, 0x0043, 0x0025, 0x0000];

// Known-folder GUIDs and interface IDs: uuid-rust defines each as a #[no_mangle] static.
unsafe extern "C" {
    pub static FOLDERID_AccountPictures: KNOWNFOLDERID;
    pub static FOLDERID_AddNewPrograms: KNOWNFOLDERID;
    pub static FOLDERID_AdminTools: KNOWNFOLDERID;
    pub static FOLDERID_AppDataDocuments: KNOWNFOLDERID;
    pub static FOLDERID_AppUpdates: KNOWNFOLDERID;
    pub static FOLDERID_CDBurning: KNOWNFOLDERID;
    pub static FOLDERID_ChangeRemovePrograms: KNOWNFOLDERID;
    pub static FOLDERID_CommonAdminTools: KNOWNFOLDERID;
    pub static FOLDERID_CommonOEMLinks: KNOWNFOLDERID;
    pub static FOLDERID_CommonPrograms: KNOWNFOLDERID;
    pub static FOLDERID_CommonStartMenu: KNOWNFOLDERID;
    pub static FOLDERID_CommonStartup: KNOWNFOLDERID;
    pub static FOLDERID_CommonTemplates: KNOWNFOLDERID;
    pub static FOLDERID_ComputerFolder: KNOWNFOLDERID;
    pub static FOLDERID_ConflictFolder: KNOWNFOLDERID;
    pub static FOLDERID_ConnectionsFolder: KNOWNFOLDERID;
    pub static FOLDERID_Contacts: KNOWNFOLDERID;
    pub static FOLDERID_ControlPanelFolder: KNOWNFOLDERID;
    pub static FOLDERID_Cookies: KNOWNFOLDERID;
    pub static FOLDERID_Desktop: KNOWNFOLDERID;
    pub static FOLDERID_DeviceMetadataStore: KNOWNFOLDERID;
    pub static FOLDERID_Documents: KNOWNFOLDERID;
    pub static FOLDERID_DocumentsLibrary: KNOWNFOLDERID;
    pub static FOLDERID_Downloads: KNOWNFOLDERID;
    pub static FOLDERID_Favorites: KNOWNFOLDERID;
    pub static FOLDERID_Fonts: KNOWNFOLDERID;
    pub static FOLDERID_GameTasks: KNOWNFOLDERID;
    pub static FOLDERID_Games: KNOWNFOLDERID;
    pub static FOLDERID_History: KNOWNFOLDERID;
    pub static FOLDERID_HomeGroup: KNOWNFOLDERID;
    pub static FOLDERID_ImplicitAppShortcuts: KNOWNFOLDERID;
    pub static FOLDERID_InternetCache: KNOWNFOLDERID;
    pub static FOLDERID_InternetFolder: KNOWNFOLDERID;
    pub static FOLDERID_Libraries: KNOWNFOLDERID;
    pub static FOLDERID_Links: KNOWNFOLDERID;
    pub static FOLDERID_LocalAppData: KNOWNFOLDERID;
    pub static FOLDERID_LocalAppDataLow: KNOWNFOLDERID;
    pub static FOLDERID_LocalizedResourcesDir: KNOWNFOLDERID;
    pub static FOLDERID_Music: KNOWNFOLDERID;
    pub static FOLDERID_MusicLibrary: KNOWNFOLDERID;
    pub static FOLDERID_NetHood: KNOWNFOLDERID;
    pub static FOLDERID_NetworkFolder: KNOWNFOLDERID;
    pub static FOLDERID_OriginalImages: KNOWNFOLDERID;
    pub static FOLDERID_PhotoAlbums: KNOWNFOLDERID;
    pub static FOLDERID_Pictures: KNOWNFOLDERID;
    pub static FOLDERID_PicturesLibrary: KNOWNFOLDERID;
    pub static FOLDERID_Playlists: KNOWNFOLDERID;
    pub static FOLDERID_PrintHood: KNOWNFOLDERID;
    pub static FOLDERID_PrintersFolder: KNOWNFOLDERID;
    pub static FOLDERID_Profile: KNOWNFOLDERID;
    pub static FOLDERID_ProgramData: KNOWNFOLDERID;
    pub static FOLDERID_ProgramFiles: KNOWNFOLDERID;
    pub static FOLDERID_ProgramFilesCommon: KNOWNFOLDERID;
    pub static FOLDERID_ProgramFilesCommonX64: KNOWNFOLDERID;
    pub static FOLDERID_ProgramFilesCommonX86: KNOWNFOLDERID;
    pub static FOLDERID_ProgramFilesX64: KNOWNFOLDERID;
    pub static FOLDERID_ProgramFilesX86: KNOWNFOLDERID;
    pub static FOLDERID_Programs: KNOWNFOLDERID;
    pub static FOLDERID_Public: KNOWNFOLDERID;
    pub static FOLDERID_PublicDesktop: KNOWNFOLDERID;
    pub static FOLDERID_PublicDocuments: KNOWNFOLDERID;
    pub static FOLDERID_PublicDownloads: KNOWNFOLDERID;
    pub static FOLDERID_PublicGameTasks: KNOWNFOLDERID;
    pub static FOLDERID_PublicLibraries: KNOWNFOLDERID;
    pub static FOLDERID_PublicMusic: KNOWNFOLDERID;
    pub static FOLDERID_PublicPictures: KNOWNFOLDERID;
    pub static FOLDERID_PublicRingtones: KNOWNFOLDERID;
    pub static FOLDERID_PublicVideos: KNOWNFOLDERID;
    pub static FOLDERID_QuickLaunch: KNOWNFOLDERID;
    pub static FOLDERID_Recent: KNOWNFOLDERID;
    pub static FOLDERID_RecordedTVLibrary: KNOWNFOLDERID;
    pub static FOLDERID_RecycleBinFolder: KNOWNFOLDERID;
    pub static FOLDERID_ResourceDir: KNOWNFOLDERID;
    pub static FOLDERID_Ringtones: KNOWNFOLDERID;
    pub static FOLDERID_RoamingAppData: KNOWNFOLDERID;
    pub static FOLDERID_SEARCH_CSC: KNOWNFOLDERID;
    pub static FOLDERID_SEARCH_MAPI: KNOWNFOLDERID;
    pub static FOLDERID_SampleMusic: KNOWNFOLDERID;
    pub static FOLDERID_SamplePictures: KNOWNFOLDERID;
    pub static FOLDERID_SamplePlaylists: KNOWNFOLDERID;
    pub static FOLDERID_SampleVideos: KNOWNFOLDERID;
    pub static FOLDERID_SavedGames: KNOWNFOLDERID;
    pub static FOLDERID_SavedSearches: KNOWNFOLDERID;
    pub static FOLDERID_Screenshots: KNOWNFOLDERID;
    pub static FOLDERID_SearchHome: KNOWNFOLDERID;
    pub static FOLDERID_SendTo: KNOWNFOLDERID;
    pub static FOLDERID_SidebarDefaultParts: KNOWNFOLDERID;
    pub static FOLDERID_SidebarParts: KNOWNFOLDERID;
    pub static FOLDERID_StartMenu: KNOWNFOLDERID;
    pub static FOLDERID_Startup: KNOWNFOLDERID;
    pub static FOLDERID_SyncManagerFolder: KNOWNFOLDERID;
    pub static FOLDERID_SyncResultsFolder: KNOWNFOLDERID;
    pub static FOLDERID_SyncSetupFolder: KNOWNFOLDERID;
    pub static FOLDERID_System: KNOWNFOLDERID;
    pub static FOLDERID_SystemX86: KNOWNFOLDERID;
    pub static FOLDERID_Templates: KNOWNFOLDERID;
    pub static FOLDERID_UserPinned: KNOWNFOLDERID;
    pub static FOLDERID_UserProfiles: KNOWNFOLDERID;
    pub static FOLDERID_UserProgramFiles: KNOWNFOLDERID;
    pub static FOLDERID_UserProgramFilesCommon: KNOWNFOLDERID;
    pub static FOLDERID_UsersFiles: KNOWNFOLDERID;
    pub static FOLDERID_UsersLibraries: KNOWNFOLDERID;
    pub static FOLDERID_Videos: KNOWNFOLDERID;
    pub static FOLDERID_VideosLibrary: KNOWNFOLDERID;
    pub static FOLDERID_Windows: KNOWNFOLDERID;
    pub static GUID_NULL: KNOWNFOLDERID;
    pub static IID_IApplicationDestinations: IID;
    pub static IID_IApplicationDocumentLists: IID;
    pub static IID_IMarshal: IID;
    pub static IID_IUnknown: IID;
}
// shobjidl.idl enum members, which bindgen prefixes with their enum tag.
use crate::island::tagKF_DEFINITION_FLAGS_KFDF_LOCAL_REDIRECT_ONLY as KFDF_LOCAL_REDIRECT_ONLY;
use crate::island::tagKF_DEFINITION_FLAGS_KFDF_PRECREATE as KFDF_PRECREATE;
use crate::island::tagKF_DEFINITION_FLAGS_KFDF_PUBLISHEXPANDEDPATH as KFDF_PUBLISHEXPANDEDPATH;
use crate::island::tagKF_DEFINITION_FLAGS_KFDF_ROAMABLE as KFDF_ROAMABLE;
use crate::island::tagKF_DEFINITION_FLAGS_KFDF_STREAM as KFDF_STREAM;
use crate::island::tagKF_CATEGORY_KF_CATEGORY_COMMON as KF_CATEGORY_COMMON;
use crate::island::tagKF_CATEGORY_KF_CATEGORY_FIXED as KF_CATEGORY_FIXED;
use crate::island::tagKF_CATEGORY_KF_CATEGORY_PERUSER as KF_CATEGORY_PERUSER;
use crate::island::tagKF_CATEGORY_KF_CATEGORY_VIRTUAL as KF_CATEGORY_VIRTUAL;
use crate::island::KNOWN_FOLDER_FLAG_KF_FLAG_CREATE as KF_FLAG_CREATE;
use crate::island::KNOWN_FOLDER_FLAG_KF_FLAG_DONT_UNEXPAND as KF_FLAG_DONT_UNEXPAND;
use crate::island::KNOWN_FOLDER_FLAG_KF_FLAG_DONT_VERIFY as KF_FLAG_DONT_VERIFY;
use crate::island::KNOWN_FOLDER_FLAG_KF_FLAG_INIT as KF_FLAG_INIT;
use crate::island::KNOWN_FOLDER_FLAG_KF_FLAG_NOT_PARENT_RELATIVE as KF_FLAG_NOT_PARENT_RELATIVE;
use crate::island::KNOWN_FOLDER_FLAG_KF_FLAG_NO_ALIAS as KF_FLAG_NO_ALIAS;
use crate::island::KNOWN_FOLDER_FLAG_KF_FLAG_SIMPLE_IDLIST as KF_FLAG_SIMPLE_IDLIST;
use crate::island::tagKF_REDIRECTION_CAPABILITIES_KF_REDIRECTION_CAPABILITIES_DENY_ALL as KF_REDIRECTION_CAPABILITIES_DENY_ALL;
use crate::island::tagKF_REDIRECT_FLAGS_KF_REDIRECT_COPY_CONTENTS as KF_REDIRECT_COPY_CONTENTS;
use crate::island::tagKF_REDIRECT_FLAGS_KF_REDIRECT_DEL_SOURCE_CONTENTS as KF_REDIRECT_DEL_SOURCE_CONTENTS;
use crate::island::SHGFP_TYPE_SHGFP_TYPE_CURRENT as SHGFP_TYPE_CURRENT;
use crate::island::SHGFP_TYPE_SHGFP_TYPE_DEFAULT as SHGFP_TYPE_DEFAULT;
// shobjidl.idl interfaces in C layout (`lpVtbl` first). The island renders them as C++
// classes (an opaque `__bindgen_vtable`), which the C bodies cannot use. Slot order is the
// widl-generated header's; each slot's type is its implementing function's signature here.
#[repr(C)]
pub struct IKnownFolder {
    pub lpVtbl: *const IKnownFolderVtbl,
}
#[repr(C)]
pub struct IKnownFolderVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut IKnownFolder, REFIID, *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut IKnownFolder) -> ULONG,
    pub Release: unsafe extern "system" fn(*mut IKnownFolder) -> ULONG,
    pub GetId: unsafe extern "system" fn(*mut IKnownFolder, *mut KNOWNFOLDERID) -> HRESULT,
    pub GetCategory: unsafe extern "system" fn(*mut IKnownFolder, *mut KF_CATEGORY) -> HRESULT,
    pub GetShellItem: unsafe extern "system" fn(*mut IKnownFolder, DWORD, REFIID, *mut *mut core::ffi::c_void) -> HRESULT,
    pub GetPath: unsafe extern "system" fn(*mut IKnownFolder, DWORD, *mut LPWSTR) -> HRESULT,
    pub SetPath: unsafe extern "system" fn(*mut IKnownFolder, DWORD, LPCWSTR) -> HRESULT,
    pub GetIDList: unsafe extern "system" fn(*mut IKnownFolder, DWORD, *mut PIDLIST_ABSOLUTE) -> HRESULT,
    pub GetFolderType: unsafe extern "system" fn(*mut IKnownFolder, *mut FOLDERTYPEID) -> HRESULT,
    pub GetRedirectionCapabilities: unsafe extern "system" fn(*mut IKnownFolder, *mut KF_REDIRECTION_CAPABILITIES) -> HRESULT,
    pub GetFolderDefinition: unsafe extern "system" fn(*mut IKnownFolder, *mut KNOWNFOLDER_DEFINITION) -> HRESULT,
}
#[repr(C)]
pub struct IKnownFolderManager {
    pub lpVtbl: *const IKnownFolderManagerVtbl,
}
#[repr(C)]
pub struct IKnownFolderManagerVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut IKnownFolderManager, REFIID, *mut *mut core::ffi::c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut IKnownFolderManager) -> ULONG,
    pub Release: unsafe extern "system" fn(*mut IKnownFolderManager) -> ULONG,
    pub FolderIdFromCsidl: unsafe extern "system" fn(*mut IKnownFolderManager, core::ffi::c_int, *mut KNOWNFOLDERID) -> HRESULT,
    pub FolderIdToCsidl: unsafe extern "system" fn(*mut IKnownFolderManager, REFKNOWNFOLDERID, *mut core::ffi::c_int) -> HRESULT,
    pub GetFolderIds: unsafe extern "system" fn(*mut IKnownFolderManager, *mut *mut KNOWNFOLDERID, *mut UINT) -> HRESULT,
    pub GetFolder: unsafe extern "system" fn(*mut IKnownFolderManager, REFKNOWNFOLDERID, *mut *mut IKnownFolder) -> HRESULT,
    pub GetFolderByName: unsafe extern "system" fn(*mut IKnownFolderManager, LPCWSTR, *mut *mut IKnownFolder) -> HRESULT,
    pub RegisterFolder: unsafe extern "system" fn(*mut IKnownFolderManager, REFKNOWNFOLDERID, *const KNOWNFOLDER_DEFINITION) -> HRESULT,
    pub UnregisterFolder: unsafe extern "system" fn(*mut IKnownFolderManager, REFKNOWNFOLDERID) -> HRESULT,
    pub FindFolderFromPath: unsafe extern "system" fn(*mut IKnownFolderManager, LPCWSTR, FFFP_MODE, *mut *mut IKnownFolder) -> HRESULT,
    pub FindFolderFromIDList: unsafe extern "system" fn(*mut IKnownFolderManager, PCIDLIST_ABSOLUTE, *mut *mut IKnownFolder) -> HRESULT,
    pub Redirect: unsafe extern "system" fn(*mut IKnownFolderManager, REFKNOWNFOLDERID, HWND, KF_REDIRECT_FLAGS, LPCWSTR, UINT, *const KNOWNFOLDERID, *mut LPWSTR) -> HRESULT,
}
#[repr(C)]
pub struct IApplicationDestinations {
    pub lpVtbl: *const IApplicationDestinationsVtbl,
}
#[repr(C)]
pub struct IApplicationDestinationsVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut IApplicationDestinations, REFIID, *mut LPVOID) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut IApplicationDestinations) -> ULONG,
    pub Release: unsafe extern "system" fn(*mut IApplicationDestinations) -> ULONG,
    pub SetAppID: unsafe extern "system" fn(*mut IApplicationDestinations, PCWSTR) -> HRESULT,
    pub RemoveDestination: unsafe extern "system" fn(*mut IApplicationDestinations, *mut IUnknown) -> HRESULT,
    pub RemoveAllDestinations: unsafe extern "system" fn(*mut IApplicationDestinations) -> HRESULT,
}
#[repr(C)]
pub struct IApplicationDocumentLists {
    pub lpVtbl: *const IApplicationDocumentListsVtbl,
}
#[repr(C)]
pub struct IApplicationDocumentListsVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut IApplicationDocumentLists, REFIID, *mut LPVOID) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut IApplicationDocumentLists) -> ULONG,
    pub Release: unsafe extern "system" fn(*mut IApplicationDocumentLists) -> ULONG,
    pub SetAppID: unsafe extern "system" fn(*mut IApplicationDocumentLists, *const WCHAR) -> HRESULT,
    pub GetList: unsafe extern "system" fn(*mut IApplicationDocumentLists, APPDOCLISTTYPE, UINT, *const IID, *mut *mut ::core::ffi::c_void) -> HRESULT,
}
// COBJMACROS the bodies call (objbase.h / shobjidl.h `#define IX_Method(This,...)`).
#[inline(always)]
unsafe fn IUnknown_QueryInterface(This: *mut IUnknown, riid: REFIID, ppv: *mut *mut c_void) -> HRESULT {
    ((*(*This).lpVtbl).QueryInterface)(This, riid as _, ppv)
}
#[inline(always)]
unsafe fn IUnknown_AddRef(This: *mut IUnknown) -> ULONG {
    ((*(*This).lpVtbl).AddRef)(This)
}
#[inline(always)]
unsafe fn IShellFolder_Release(This: *mut IShellFolder) -> ULONG {
    ((*(*This).lpVtbl).Release)(This)
}
#[inline(always)]
unsafe fn IKnownFolder_AddRef(This: *mut IKnownFolder) -> ULONG {
    ((*(*This).lpVtbl).AddRef)(This)
}
#[inline(always)]
unsafe fn IKnownFolder_Release(This: *mut IKnownFolder) -> ULONG {
    ((*(*This).lpVtbl).Release)(This)
}
#[inline(always)]
unsafe fn IKnownFolderManager_AddRef(This: *mut IKnownFolderManager) -> ULONG {
    ((*(*This).lpVtbl).AddRef)(This)
}

// Names the rest of the crate already declares once.
use crate::shell32::utils_support::E_NOT_SUFFICIENT_BUFFER;
use crate::win32::{IsEqualIID, PathFindFileNameW, _wcsicmp as wcsicmp, _wcsnicmp as wcsnicmp, strcpy, strlen};
use win32macros_rust::{debugstr_guid, debugstr_w};
// winreg.h `((HKEY)(LONG_PTR)(LONG)0x80000003)`, spelled as win32.rs spells HKEY_LOCAL_MACHINE.
const HKEY_USERS: HKEY = 0x8000_0003u32 as i32 as isize as HKEY;
// shellapi.h
const FOF_NO_UI: u32 = FOF_SILENT | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_NOCONFIRMMKDIR;
// shobjidl.idl `typedef enum APPDOCLISTTYPE { ADLT_RECENT, ADLT_FREQUENT }`: a C enum is an int.
pub type APPDOCLISTTYPE = core::ffi::c_int;
// shellpath.c's own #defines.
const VALID_SHORT_PATH_CHAR_CLASSES: u32 =
    PATH_CHAR_CLASS_DOT | PATH_CHAR_CLASS_BACKSLASH | PATH_CHAR_CLASS_COLON | PATH_CHAR_CLASS_OTHER_VALID;
const MSDOS_8DOT3_LEN: u32 = 12; // MS-DOS 8.3 filename == length 12
const MSDOS_8DOT3_FILENAME_TITLE_LEN: INT = 8;
unsafe extern "C" {
    fn _snwprintf(buf: *mut WCHAR, count: usize, fmt: *const WCHAR, ...) -> core::ffi::c_int;
}
unsafe extern "system" {
    fn ConvertSidToStringSidW(Sid: PSID, StringSid: *mut LPWSTR) -> BOOL;
}
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_014090555272: [u16; 10] = [0x004Fu16, 0x0045, 0x004D, 0x0020, 0x004C, 0x0069, 0x006E, 0x006B, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_03AADE0086BA: [u16; 9] = [0x004Du16, 0x0079, 0x0020, 0x0056, 0x0069, 0x0064, 0x0065, 0x006F, 0x0000];
pub static RUSTCONV_C2R_WSTR_06542F4F6109: [u16; 16] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0058, 0x0036, 0x0034, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_06754F18EF72: [u16; 12] = [
    0x0050u16, 0x0068, 0x006F, 0x0074, 0x006F, 0x0041, 0x006C, 0x0062, 0x0075, 0x006D,
    0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_078A83E58BED: [u16; 124] = [
    0x003Au16, 0x003A, 0x007B, 0x0032, 0x0031, 0x0045, 0x0043, 0x0032, 0x0030, 0x0032,
    0x0030, 0x002D, 0x0033, 0x0041, 0x0045, 0x0041, 0x002D, 0x0031, 0x0030, 0x0036,
    0x0039, 0x002D, 0x0041, 0x0032, 0x0044, 0x0044, 0x002D, 0x0030, 0x0038, 0x0030,
    0x0030, 0x0032, 0x0042, 0x0033, 0x0030, 0x0033, 0x0030, 0x0039, 0x0044, 0x007D,
    0x005C, 0x003A, 0x003A, 0x007B, 0x0039, 0x0043, 0x0037, 0x0033, 0x0046, 0x0035,
    0x0045, 0x0035, 0x002D, 0x0037, 0x0041, 0x0045, 0x0037, 0x002D, 0x0034, 0x0045,
    0x0033, 0x0032, 0x002D, 0x0041, 0x0038, 0x0045, 0x0038, 0x002D, 0x0038, 0x0044,
    0x0032, 0x0033, 0x0042, 0x0038, 0x0035, 0x0032, 0x0035, 0x0035, 0x0042, 0x0046,
    0x007D, 0x005C, 0x003A, 0x003A, 0x007B, 0x0042, 0x0043, 0x0034, 0x0038, 0x0042,
    0x0033, 0x0032, 0x0046, 0x002D, 0x0035, 0x0039, 0x0031, 0x0030, 0x002D, 0x0034,
    0x0037, 0x0046, 0x0035, 0x002D, 0x0038, 0x0035, 0x0037, 0x0030, 0x002D, 0x0035,
    0x0030, 0x0037, 0x0034, 0x0041, 0x0038, 0x0041, 0x0035, 0x0036, 0x0033, 0x0036,
    0x0041, 0x007D, 0x002C, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_08296FAE6586: [u16; 80] = [
    0x003Au16, 0x003A, 0x007B, 0x0030, 0x0033, 0x0031, 0x0045, 0x0034, 0x0038, 0x0032,
    0x0035, 0x002D, 0x0037, 0x0042, 0x0039, 0x0034, 0x002D, 0x0034, 0x0064, 0x0063,
    0x0033, 0x002D, 0x0042, 0x0031, 0x0033, 0x0031, 0x002D, 0x0045, 0x0039, 0x0034,
    0x0036, 0x0042, 0x0034, 0x0034, 0x0043, 0x0038, 0x0044, 0x0044, 0x0035, 0x007D,
    0x005C, 0x007B, 0x0037, 0x0062, 0x0030, 0x0064, 0x0062, 0x0031, 0x0037, 0x0064,
    0x002D, 0x0039, 0x0063, 0x0064, 0x0032, 0x002D, 0x0034, 0x0061, 0x0039, 0x0033,
    0x002D, 0x0039, 0x0037, 0x0033, 0x0033, 0x002D, 0x0034, 0x0036, 0x0063, 0x0063,
    0x0038, 0x0039, 0x0030, 0x0032, 0x0032, 0x0065, 0x0037, 0x0063, 0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_09B2BC9D4394: [u16; 41] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0020, 0x0045,
    0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x0051, 0x0075,
    0x0069, 0x0063, 0x006B, 0x0020, 0x004C, 0x0061, 0x0075, 0x006E, 0x0063, 0x0068,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_0B0E2E22945D: [u16; 21] = [
    0x0041u16, 0x0064, 0x006D, 0x0069, 0x006E, 0x0069, 0x0073, 0x0074, 0x0072, 0x0061,
    0x0074, 0x0069, 0x0076, 0x0065, 0x0020, 0x0054, 0x006F, 0x006F, 0x006C, 0x0073,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_0B704D722FBD: [u16; 16] = [
    0x0041u16, 0x0070, 0x0070, 0x0044, 0x0061, 0x0074, 0x0061, 0x005C, 0x0052, 0x006F,
    0x0061, 0x006D, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_0C0109F34C1F: [u16; 8] = [0x004Eu16, 0x0065, 0x0074, 0x0048, 0x006F, 0x006F, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_0ED6AC942090: [u16; 9] = [0x004Du16, 0x0079, 0x0020, 0x004D, 0x0075, 0x0073, 0x0069, 0x0063, 0x0000];
pub static RUSTCONV_C2R_WSTR_0ED8D5CA999D: [u16; 16] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0058, 0x0038, 0x0036, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_0F0B22C1B799: [u16; 19] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C, 0x0050, 0x0061, 0x006E,
    0x0065, 0x006C, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_10AC2F4AA0CF: [u16; 10] = [0x0043u16, 0x0053, 0x0043, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_11673FD50045: [u16; 9] = [0x0050u16, 0x0065, 0x0072, 0x0073, 0x006F, 0x006E, 0x0061, 0x006C, 0x0000];
pub static RUSTCONV_C2R_WSTR_12C51E801500: [u16; 12] = [
    0x0052u16, 0x0065, 0x0073, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0044, 0x0069,
    0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_1301BC19A359: [u16; 6] = [0x0046u16, 0x006F, 0x006E, 0x0074, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_160D231C789A: [u16; 15] = [
    0x0050u16, 0x0072, 0x0069, 0x006E, 0x0074, 0x0065, 0x0072, 0x0073, 0x0046, 0x006F,
    0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_169A334C2AC2: [u16; 34] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0041, 0x0063,
    0x0063, 0x006F, 0x0075, 0x006E, 0x0074, 0x0050, 0x0069, 0x0063, 0x0074, 0x0075,
    0x0072, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_197A50763AD4: [u16; 34] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x0053, 0x0069,
    0x0064, 0x0065, 0x0062, 0x0061, 0x0072, 0x005C, 0x0047, 0x0061, 0x0064, 0x0067,
    0x0065, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_198FE2048F6A: [u16; 10] = [0x0052u16, 0x0069, 0x006E, 0x0067, 0x0074, 0x006F, 0x006E, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_1A255237464E: [u16; 13] = [
    0x004Du16, 0x0075, 0x0073, 0x0069, 0x0063, 0x004C, 0x0069, 0x0062, 0x0072, 0x0061,
    0x0072, 0x0079, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_1A89CDFC4B57: [u16; 6] = [0x0047u16, 0x0061, 0x006D, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_1B220AD077A8: [u16; 19] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0043, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_1CCAFF8D3A50: [u16; 18] = [
    0x0043u16, 0x006F, 0x006E, 0x006E, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E,
    0x0073, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_1D28749B1568: [u16; 10] = [0x0047u16, 0x0061, 0x006D, 0x0065, 0x0054, 0x0061, 0x0073, 0x006B, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_1DC3471BA0AE: [u16; 82] = [
    0x003Au16, 0x003A, 0x007B, 0x0032, 0x0031, 0x0045, 0x0043, 0x0032, 0x0030, 0x0032,
    0x0030, 0x002D, 0x0033, 0x0041, 0x0045, 0x0041, 0x002D, 0x0031, 0x0030, 0x0036,
    0x0039, 0x002D, 0x0041, 0x0032, 0x0044, 0x0044, 0x002D, 0x0030, 0x0038, 0x0030,
    0x0030, 0x0032, 0x0042, 0x0033, 0x0030, 0x0033, 0x0030, 0x0039, 0x0044, 0x007D,
    0x005C, 0x003A, 0x003A, 0x007B, 0x0031, 0x0035, 0x0065, 0x0061, 0x0065, 0x0039,
    0x0032, 0x0065, 0x002D, 0x0066, 0x0031, 0x0037, 0x0061, 0x002D, 0x0034, 0x0034,
    0x0033, 0x0031, 0x002D, 0x0039, 0x0066, 0x0032, 0x0038, 0x002D, 0x0038, 0x0030,
    0x0035, 0x0065, 0x0034, 0x0038, 0x0032, 0x0064, 0x0061, 0x0066, 0x0064, 0x0034,
    0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_1EFC5B09B7E8: [u16; 80] = [
    0x003Au16, 0x003A, 0x007B, 0x0035, 0x0039, 0x0030, 0x0033, 0x0031, 0x0061, 0x0034,
    0x0037, 0x002D, 0x0033, 0x0066, 0x0037, 0x0032, 0x002D, 0x0034, 0x0034, 0x0061,
    0x0037, 0x002D, 0x0038, 0x0039, 0x0063, 0x0035, 0x002D, 0x0035, 0x0035, 0x0039,
    0x0035, 0x0066, 0x0065, 0x0036, 0x0062, 0x0033, 0x0030, 0x0065, 0x0065, 0x007D,
    0x005C, 0x007B, 0x0034, 0x0042, 0x0044, 0x0038, 0x0044, 0x0035, 0x0037, 0x0031,
    0x002D, 0x0036, 0x0044, 0x0031, 0x0039, 0x002D, 0x0034, 0x0038, 0x0044, 0x0033,
    0x002D, 0x0042, 0x0045, 0x0039, 0x0037, 0x002D, 0x0034, 0x0032, 0x0032, 0x0032,
    0x0032, 0x0030, 0x0030, 0x0038, 0x0030, 0x0045, 0x0034, 0x0033, 0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_1F3FAC60445B: [u16; 17] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0020, 0x0046, 0x0061, 0x0076,
    0x006F, 0x0072, 0x0069, 0x0074, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_226DAD948E43: [u16; 10] = [0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0058, 0x0038, 0x0036, 0x0000];
pub static RUSTCONV_C2R_WSTR_22A29D219237: [u16; 17] = [
    0x0041u16, 0x0070, 0x0070, 0x0044, 0x0061, 0x0074, 0x0061, 0x005C, 0x004C, 0x006F,
    0x0063, 0x0061, 0x006C, 0x004C, 0x006F, 0x0077, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_27F74D1A57CF: [u16; 80] = [
    0x003Au16, 0x003A, 0x007B, 0x0035, 0x0039, 0x0030, 0x0033, 0x0031, 0x0061, 0x0034,
    0x0037, 0x002D, 0x0033, 0x0066, 0x0037, 0x0032, 0x002D, 0x0034, 0x0034, 0x0061,
    0x0037, 0x002D, 0x0038, 0x0039, 0x0063, 0x0035, 0x002D, 0x0035, 0x0035, 0x0039,
    0x0035, 0x0066, 0x0065, 0x0036, 0x0062, 0x0033, 0x0030, 0x0065, 0x0065, 0x007D,
    0x005C, 0x007B, 0x0037, 0x0064, 0x0031, 0x0064, 0x0033, 0x0061, 0x0030, 0x0034,
    0x002D, 0x0064, 0x0065, 0x0062, 0x0062, 0x002D, 0x0034, 0x0031, 0x0031, 0x0035,
    0x002D, 0x0039, 0x0035, 0x0063, 0x0066, 0x002D, 0x0032, 0x0066, 0x0032, 0x0039,
    0x0064, 0x0061, 0x0032, 0x0039, 0x0032, 0x0030, 0x0064, 0x0061, 0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_281B1D303196: [u16; 16] = [
    0x0053u16, 0x0079, 0x006E, 0x0063, 0x0053, 0x0065, 0x0074, 0x0075, 0x0070, 0x0046,
    0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_2A40554B54B0: [u16; 16] = [
    0x0053u16, 0x0061, 0x006D, 0x0070, 0x006C, 0x0065, 0x0050, 0x006C, 0x0061, 0x0079,
    0x006C, 0x0069, 0x0073, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_2A4A69D98BBA: [u16; 22] = [
    0x004Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0069, 0x007A, 0x0065, 0x0064, 0x0052,
    0x0065, 0x0073, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0073, 0x0044, 0x0069,
    0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_2AB4B2FEB5AE: [u16; 22] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0043, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0058, 0x0038,
    0x0036, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_2AB617E62EC5: [u16; 41] = [
    0x003Au16, 0x003A, 0x007B, 0x0045, 0x0044, 0x0032, 0x0032, 0x0038, 0x0046, 0x0044,
    0x0046, 0x002D, 0x0039, 0x0045, 0x0041, 0x0038, 0x002D, 0x0034, 0x0038, 0x0037,
    0x0030, 0x002D, 0x0038, 0x0033, 0x0062, 0x0031, 0x002D, 0x0039, 0x0036, 0x0062,
    0x0030, 0x0032, 0x0043, 0x0046, 0x0045, 0x0030, 0x0044, 0x0035, 0x0032, 0x007D,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_2B9FAB1CA91C: [u16; 12] = [
    0x0053u16, 0x0063, 0x0072, 0x0065, 0x0065, 0x006E, 0x0073, 0x0068, 0x006F, 0x0074,
    0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_2C9147A19CF9: [u16; 15] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0020, 0x0053, 0x0074, 0x0061,
    0x0072, 0x0074, 0x0075, 0x0070, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_2DAD3ED088D1: [u16; 80] = [
    0x003Au16, 0x003A, 0x007B, 0x0030, 0x0033, 0x0031, 0x0045, 0x0034, 0x0038, 0x0032,
    0x0035, 0x002D, 0x0037, 0x0042, 0x0039, 0x0034, 0x002D, 0x0034, 0x0064, 0x0063,
    0x0033, 0x002D, 0x0042, 0x0031, 0x0033, 0x0031, 0x002D, 0x0045, 0x0039, 0x0034,
    0x0036, 0x0042, 0x0034, 0x0034, 0x0043, 0x0038, 0x0044, 0x0044, 0x0035, 0x007D,
    0x005C, 0x007B, 0x0032, 0x0031, 0x0031, 0x0032, 0x0041, 0x0042, 0x0030, 0x0041,
    0x002D, 0x0043, 0x0038, 0x0036, 0x0041, 0x002D, 0x0034, 0x0066, 0x0066, 0x0065,
    0x002D, 0x0041, 0x0033, 0x0036, 0x0038, 0x002D, 0x0030, 0x0044, 0x0045, 0x0039,
    0x0036, 0x0045, 0x0034, 0x0037, 0x0030, 0x0031, 0x0032, 0x0045, 0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_3538E4B8F2B1: [u16; 15] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0020, 0x0044, 0x0065, 0x0073,
    0x006B, 0x0074, 0x006F, 0x0070, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_36DEA544C986: [u16; 16] = [
    0x0041u16, 0x0063, 0x0063, 0x006F, 0x0075, 0x006E, 0x0074, 0x0050, 0x0069, 0x0063,
    0x0074, 0x0075, 0x0072, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_36FC17897332: [u16; 11] = [
    0x004Du16, 0x0041, 0x0050, 0x0049, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_37ED4D93E85D: [u16; 82] = [
    0x003Au16, 0x003A, 0x007B, 0x0032, 0x0031, 0x0045, 0x0043, 0x0032, 0x0030, 0x0032,
    0x0030, 0x002D, 0x0033, 0x0041, 0x0045, 0x0041, 0x002D, 0x0031, 0x0030, 0x0036,
    0x0039, 0x002D, 0x0041, 0x0032, 0x0044, 0x0044, 0x002D, 0x0030, 0x0038, 0x0030,
    0x0030, 0x0032, 0x0042, 0x0033, 0x0030, 0x0033, 0x0030, 0x0039, 0x0044, 0x007D,
    0x005C, 0x003A, 0x003A, 0x007B, 0x0037, 0x0030, 0x0030, 0x0037, 0x0041, 0x0043,
    0x0043, 0x0037, 0x002D, 0x0033, 0x0032, 0x0030, 0x0032, 0x002D, 0x0031, 0x0031,
    0x0044, 0x0031, 0x002D, 0x0041, 0x0041, 0x0044, 0x0032, 0x002D, 0x0030, 0x0030,
    0x0038, 0x0030, 0x0035, 0x0046, 0x0043, 0x0031, 0x0032, 0x0037, 0x0030, 0x0045,
    0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_385883E6D98B: [u16; 41] = [
    0x003Au16, 0x003A, 0x007B, 0x0032, 0x0031, 0x0045, 0x0043, 0x0032, 0x0030, 0x0032,
    0x0030, 0x002D, 0x0033, 0x0041, 0x0045, 0x0041, 0x002D, 0x0031, 0x0030, 0x0036,
    0x0039, 0x002D, 0x0041, 0x0032, 0x0044, 0x0044, 0x002D, 0x0030, 0x0038, 0x0030,
    0x0030, 0x0032, 0x0042, 0x0033, 0x0030, 0x0033, 0x0030, 0x0039, 0x0044, 0x007D,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_3937758B1EBC: [u16; 41] = [
    0x003Au16, 0x003A, 0x007B, 0x0032, 0x0030, 0x0044, 0x0030, 0x0034, 0x0046, 0x0045,
    0x0030, 0x002D, 0x0033, 0x0041, 0x0045, 0x0041, 0x002D, 0x0031, 0x0030, 0x0036,
    0x0039, 0x002D, 0x0041, 0x0032, 0x0044, 0x0038, 0x002D, 0x0030, 0x0038, 0x0030,
    0x0030, 0x0032, 0x0042, 0x0033, 0x0030, 0x0033, 0x0030, 0x0039, 0x0044, 0x007D,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_39ECDE523F10: [u16; 11] = [
    0x0053u16, 0x0074, 0x0061, 0x0072, 0x0074, 0x0020, 0x004D, 0x0065, 0x006E, 0x0075,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_3AC0AD5FE540: [u16; 15] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0020, 0x0041, 0x0070, 0x0070,
    0x0044, 0x0061, 0x0074, 0x0061, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_3BA145761959: [u16; 13] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_3CDA2BC6D89C: [u16; 16] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0020, 0x0050, 0x0072, 0x006F,
    0x0067, 0x0072, 0x0061, 0x006D, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_3DEC42F95FB9: [u16; 21] = [
    0x0044u16, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0073, 0x002E,
    0x006C, 0x0069, 0x0062, 0x0072, 0x0061, 0x0072, 0x0079, 0x002D, 0x006D, 0x0073,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_3EFC7EE3679B: [u16; 14] = [
    0x004Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0020, 0x0041, 0x0070, 0x0070, 0x0044,
    0x0061, 0x0074, 0x0061, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_40FA6F912E33: [u16; 29] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0053, 0x0074,
    0x0061, 0x0072, 0x0074, 0x0020, 0x004D, 0x0065, 0x006E, 0x0075, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_42D6A5898486: [u16; 25] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0053, 0x0065,
    0x006E, 0x0064, 0x0054, 0x006F, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_49CB870A7EFA: [u16; 12] = [
    0x0053u16, 0x006C, 0x0069, 0x0064, 0x0065, 0x0020, 0x0053, 0x0068, 0x006F, 0x0077,
    0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_4A74B7D58DE4: [u16; 26] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0048, 0x0069,
    0x0073, 0x0074, 0x006F, 0x0072, 0x0079, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_4B3A5B737EE2: [u16; 38] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0044, 0x0065,
    0x0076, 0x0069, 0x0063, 0x0065, 0x004D, 0x0065, 0x0074, 0x0061, 0x0064, 0x0061,
    0x0074, 0x0061, 0x0053, 0x0074, 0x006F, 0x0072, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_4C47AB5118F7: [u16; 82] = [
    0x003Au16, 0x003A, 0x007B, 0x0032, 0x0031, 0x0045, 0x0043, 0x0032, 0x0030, 0x0032,
    0x0030, 0x002D, 0x0033, 0x0041, 0x0045, 0x0041, 0x002D, 0x0031, 0x0030, 0x0036,
    0x0039, 0x002D, 0x0041, 0x0032, 0x0044, 0x0044, 0x002D, 0x0030, 0x0038, 0x0030,
    0x0030, 0x0032, 0x0042, 0x0033, 0x0030, 0x0033, 0x0030, 0x0039, 0x0044, 0x007D,
    0x005C, 0x003A, 0x003A, 0x007B, 0x0037, 0x0062, 0x0038, 0x0031, 0x0062, 0x0065,
    0x0036, 0x0061, 0x002D, 0x0063, 0x0065, 0x0032, 0x0062, 0x002D, 0x0034, 0x0036,
    0x0037, 0x0036, 0x002D, 0x0061, 0x0032, 0x0039, 0x0065, 0x002D, 0x0065, 0x0062,
    0x0039, 0x0030, 0x0037, 0x0061, 0x0035, 0x0031, 0x0032, 0x0036, 0x0063, 0x0035,
    0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_4DDEACBD32AB: [u16; 16] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0052, 0x0069, 0x006E, 0x0067,
    0x0074, 0x006F, 0x006E, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_4E73FCBAACF2: [u16; 22] = [
    0x0044u16, 0x0065, 0x0076, 0x0069, 0x0063, 0x0065, 0x0020, 0x004D, 0x0065, 0x0074,
    0x0061, 0x0064, 0x0061, 0x0074, 0x0061, 0x0020, 0x0053, 0x0074, 0x006F, 0x0072,
    0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_4EB9978A3637: [u16; 10] = [0x004Du16, 0x0079, 0x0020, 0x0056, 0x0069, 0x0064, 0x0065, 0x006F, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_5076D14EBD48: [u16; 16] = [
    0x0053u16, 0x0061, 0x006D, 0x0070, 0x006C, 0x0065, 0x0020, 0x0050, 0x0069, 0x0063,
    0x0074, 0x0075, 0x0072, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_53424C4FA56C: [u16; 13] = [
    0x0055u16, 0x0073, 0x0065, 0x0072, 0x0050, 0x0072, 0x006F, 0x0066, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_542DE856A43D: [u16; 41] = [
    0x003Au16, 0x003A, 0x007B, 0x0046, 0x0030, 0x0032, 0x0043, 0x0031, 0x0041, 0x0030,
    0x0044, 0x002D, 0x0042, 0x0045, 0x0032, 0x0031, 0x002D, 0x0034, 0x0033, 0x0035,
    0x0030, 0x002D, 0x0038, 0x0038, 0x0042, 0x0030, 0x002D, 0x0037, 0x0033, 0x0036,
    0x0037, 0x0046, 0x0043, 0x0039, 0x0036, 0x0045, 0x0046, 0x0033, 0x0043, 0x007D,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_55F2CFDC6531: [u16; 25] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0052, 0x0065,
    0x0063, 0x0065, 0x006E, 0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_56F88486FC15: [u16; 41] = [
    0x003Au16, 0x003A, 0x007B, 0x0035, 0x0039, 0x0030, 0x0033, 0x0031, 0x0061, 0x0034,
    0x0037, 0x002D, 0x0033, 0x0066, 0x0037, 0x0032, 0x002D, 0x0034, 0x0034, 0x0061,
    0x0037, 0x002D, 0x0038, 0x0039, 0x0063, 0x0035, 0x002D, 0x0035, 0x0035, 0x0039,
    0x0035, 0x0066, 0x0065, 0x0036, 0x0062, 0x0033, 0x0030, 0x0065, 0x0065, 0x007D,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_5804B52F7D75: [u16; 15] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0020, 0x0053, 0x0074, 0x0061,
    0x0072, 0x0074, 0x0055, 0x0070, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5926D68261C3: [u16; 16] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0044, 0x0069, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5A52AE932343: [u16; 10] = [0x0050u16, 0x006C, 0x0061, 0x0079, 0x006C, 0x0069, 0x0073, 0x0074, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_5A7A088B7CC1: [u16; 14] = [
    0x0056u16, 0x0069, 0x0064, 0x0065, 0x006F, 0x0073, 0x004C, 0x0069, 0x0062, 0x0072,
    0x0061, 0x0072, 0x0079, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5C8D7D3A3E3A: [u16; 33] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0020, 0x0046, 0x0069,
    0x006C, 0x0065, 0x0073, 0x0020, 0x0028, 0x0078, 0x0038, 0x0036, 0x0029, 0x005C,
    0x0043, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0020, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5EEAD82BDDBD: [u16; 17] = [
    0x0053u16, 0x0061, 0x006D, 0x0070, 0x006C, 0x0065, 0x0020, 0x0050, 0x006C, 0x0061,
    0x0079, 0x006C, 0x0069, 0x0073, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_5EFDFBAF7F2F: [u16; 16] = [
    0x0048u16, 0x006F, 0x006D, 0x0065, 0x0047, 0x0072, 0x006F, 0x0075, 0x0070, 0x0046,
    0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_613DCCAEC2ED: [u16; 82] = [
    0x003Au16, 0x003A, 0x007B, 0x0032, 0x0031, 0x0045, 0x0043, 0x0032, 0x0030, 0x0032,
    0x0030, 0x002D, 0x0033, 0x0041, 0x0045, 0x0041, 0x002D, 0x0031, 0x0030, 0x0036,
    0x0039, 0x002D, 0x0041, 0x0032, 0x0044, 0x0044, 0x002D, 0x0030, 0x0038, 0x0030,
    0x0030, 0x0032, 0x0042, 0x0033, 0x0030, 0x0033, 0x0030, 0x0039, 0x0044, 0x007D,
    0x005C, 0x003A, 0x003A, 0x007B, 0x0032, 0x0032, 0x0032, 0x0037, 0x0041, 0x0032,
    0x0038, 0x0030, 0x002D, 0x0033, 0x0041, 0x0045, 0x0041, 0x002D, 0x0031, 0x0030,
    0x0036, 0x0039, 0x002D, 0x0041, 0x0032, 0x0044, 0x0045, 0x002D, 0x0030, 0x0038,
    0x0030, 0x0030, 0x0032, 0x0042, 0x0033, 0x0030, 0x0033, 0x0030, 0x0039, 0x0044,
    0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_625FF436E55B: [u16; 12] = [
    0x004Du16, 0x0079, 0x0020, 0x0050, 0x0069, 0x0063, 0x0074, 0x0075, 0x0072, 0x0065,
    0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_662FBCFF54BA: [u16; 123] = [
    0x003Au16, 0x003A, 0x007B, 0x0032, 0x0031, 0x0045, 0x0043, 0x0032, 0x0030, 0x0032,
    0x0030, 0x002D, 0x0033, 0x0041, 0x0045, 0x0041, 0x002D, 0x0031, 0x0030, 0x0036,
    0x0039, 0x002D, 0x0041, 0x0032, 0x0044, 0x0044, 0x002D, 0x0030, 0x0038, 0x0030,
    0x0030, 0x0032, 0x0042, 0x0033, 0x0030, 0x0033, 0x0030, 0x0039, 0x0044, 0x007D,
    0x005C, 0x003A, 0x003A, 0x007B, 0x0037, 0x0062, 0x0038, 0x0031, 0x0062, 0x0065,
    0x0036, 0x0061, 0x002D, 0x0063, 0x0065, 0x0032, 0x0062, 0x002D, 0x0034, 0x0036,
    0x0037, 0x0036, 0x002D, 0x0061, 0x0032, 0x0039, 0x0065, 0x002D, 0x0065, 0x0062,
    0x0039, 0x0030, 0x0037, 0x0061, 0x0035, 0x0031, 0x0032, 0x0036, 0x0063, 0x0035,
    0x007D, 0x005C, 0x003A, 0x003A, 0x007B, 0x0064, 0x0034, 0x0035, 0x0030, 0x0061,
    0x0038, 0x0061, 0x0031, 0x002D, 0x0039, 0x0035, 0x0036, 0x0038, 0x002D, 0x0034,
    0x0035, 0x0063, 0x0037, 0x002D, 0x0039, 0x0063, 0x0030, 0x0065, 0x002D, 0x0062,
    0x0034, 0x0066, 0x0039, 0x0066, 0x0062, 0x0034, 0x0035, 0x0033, 0x0037, 0x0062,
    0x0064, 0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_66541C0AC987: [u16; 7] = [0x0053u16, 0x0065, 0x006E, 0x0064, 0x0054, 0x006F, 0x0000];
pub static RUSTCONV_C2R_WSTR_66834094F7C9: [u16; 11] = [
    0x0053u16, 0x0061, 0x0076, 0x0065, 0x0064, 0x0047, 0x0061, 0x006D, 0x0065, 0x0073,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_6AEE32C584E5: [u16; 9] = [0x0050u16, 0x0069, 0x0063, 0x0074, 0x0075, 0x0072, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_6B4DC30CB38A: [u16; 8] = [0x0047u16, 0x0061, 0x0064, 0x0067, 0x0065, 0x0074, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_6E6144D673AF: [u16; 18] = [
    0x0053u16, 0x0079, 0x006E, 0x0063, 0x0052, 0x0065, 0x0073, 0x0075, 0x006C, 0x0074,
    0x0073, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_74B5C3A2533B: [u16; 36] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0050, 0x0072,
    0x0069, 0x006E, 0x0074, 0x0065, 0x0072, 0x0020, 0x0053, 0x0068, 0x006F, 0x0072,
    0x0074, 0x0063, 0x0075, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_755493341BF4: [u16; 80] = [
    0x003Au16, 0x003A, 0x007B, 0x0035, 0x0039, 0x0030, 0x0033, 0x0031, 0x0061, 0x0034,
    0x0037, 0x002D, 0x0033, 0x0066, 0x0037, 0x0032, 0x002D, 0x0034, 0x0034, 0x0061,
    0x0037, 0x002D, 0x0038, 0x0039, 0x0063, 0x0035, 0x002D, 0x0035, 0x0035, 0x0039,
    0x0035, 0x0066, 0x0065, 0x0036, 0x0062, 0x0033, 0x0030, 0x0065, 0x0065, 0x007D,
    0x005C, 0x007B, 0x0046, 0x0044, 0x0044, 0x0033, 0x0039, 0x0041, 0x0044, 0x0030,
    0x002D, 0x0032, 0x0033, 0x0038, 0x0046, 0x002D, 0x0034, 0x0036, 0x0041, 0x0046,
    0x002D, 0x0041, 0x0044, 0x0042, 0x0034, 0x002D, 0x0036, 0x0043, 0x0038, 0x0035,
    0x0034, 0x0038, 0x0030, 0x0033, 0x0036, 0x0039, 0x0043, 0x0037, 0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_7565945B3949: [u16; 15] = [
    0x0053u16, 0x0061, 0x006D, 0x0070, 0x006C, 0x0065, 0x0050, 0x0069, 0x0063, 0x0074,
    0x0075, 0x0072, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_75E20B0E822E: [u16; 6] = [0x004Cu16, 0x0069, 0x006E, 0x006B, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_778D293C8046: [u16; 24] = [
    0x0057u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x0053, 0x0069,
    0x0064, 0x0065, 0x0062, 0x0061, 0x0072, 0x005C, 0x0047, 0x0061, 0x0064, 0x0067,
    0x0065, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_77F0D2636DA7: [u16; 48] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x0050, 0x0068,
    0x006F, 0x0074, 0x006F, 0x0020, 0x0047, 0x0061, 0x006C, 0x006C, 0x0065, 0x0072,
    0x0079, 0x005C, 0x004F, 0x0072, 0x0069, 0x0067, 0x0069, 0x006E, 0x0061, 0x006C,
    0x0020, 0x0049, 0x006D, 0x0061, 0x0067, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_7A47CA94B9CC: [u16; 10] = [0x0054u16, 0x0065, 0x006D, 0x0070, 0x006C, 0x0061, 0x0074, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_7B34CBF14453: [u16; 49] = [
    0x0073u16, 0x0068, 0x0065, 0x006C, 0x006C, 0x003A, 0x003A, 0x003A, 0x007B, 0x0042,
    0x0044, 0x0037, 0x0041, 0x0032, 0x0045, 0x0037, 0x0042, 0x002D, 0x0032, 0x0031,
    0x0043, 0x0042, 0x002D, 0x0034, 0x0031, 0x0062, 0x0032, 0x002D, 0x0041, 0x0030,
    0x0038, 0x0036, 0x002D, 0x0042, 0x0033, 0x0030, 0x0039, 0x0036, 0x0038, 0x0030,
    0x0043, 0x0036, 0x0042, 0x0037, 0x0045, 0x007D, 0x005C, 0x002A, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_7B81D1811955: [u16; 17] = [
    0x0055u16, 0x0073, 0x0065, 0x0072, 0x0073, 0x0046, 0x0069, 0x006C, 0x0065, 0x0073,
    0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_7BD71B7E353E: [u16; 22] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0044, 0x0069, 0x0072, 0x0020, 0x0028, 0x0078, 0x0038, 0x0036,
    0x0029, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_7CD74E877CFF: [u16; 21] = [
    0x0041u16, 0x0064, 0x0064, 0x004E, 0x0065, 0x0077, 0x0050, 0x0072, 0x006F, 0x0067,
    0x0072, 0x0061, 0x006D, 0x0073, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_7D090CD49D88: [u16; 10] = [0x0046u16, 0x0061, 0x0076, 0x006F, 0x0072, 0x0069, 0x0074, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_7D29A8C770CA: [u16; 124] = [
    0x003Au16, 0x003A, 0x007B, 0x0032, 0x0031, 0x0045, 0x0043, 0x0032, 0x0030, 0x0032,
    0x0030, 0x002D, 0x0033, 0x0041, 0x0045, 0x0041, 0x002D, 0x0031, 0x0030, 0x0036,
    0x0039, 0x002D, 0x0041, 0x0032, 0x0044, 0x0044, 0x002D, 0x0030, 0x0038, 0x0030,
    0x0030, 0x0032, 0x0042, 0x0033, 0x0030, 0x0033, 0x0030, 0x0039, 0x0044, 0x007D,
    0x005C, 0x003A, 0x003A, 0x007B, 0x0039, 0x0043, 0x0037, 0x0033, 0x0046, 0x0035,
    0x0045, 0x0035, 0x002D, 0x0037, 0x0041, 0x0045, 0x0037, 0x002D, 0x0034, 0x0045,
    0x0033, 0x0032, 0x002D, 0x0041, 0x0038, 0x0045, 0x0038, 0x002D, 0x0038, 0x0044,
    0x0032, 0x0033, 0x0042, 0x0038, 0x0035, 0x0032, 0x0035, 0x0035, 0x0042, 0x0046,
    0x007D, 0x005C, 0x003A, 0x003A, 0x007B, 0x0045, 0x0034, 0x0031, 0x0033, 0x0044,
    0x0030, 0x0034, 0x0030, 0x002D, 0x0036, 0x0037, 0x0038, 0x0038, 0x002D, 0x0034,
    0x0043, 0x0032, 0x0032, 0x002D, 0x0039, 0x0035, 0x0037, 0x0045, 0x002D, 0x0031,
    0x0037, 0x0035, 0x0044, 0x0031, 0x0043, 0x0035, 0x0031, 0x0033, 0x0041, 0x0033,
    0x0034, 0x007D, 0x002C, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_7DD350FE0D9B: [u16; 10] = [0x0044u16, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_7E503732A468: [u16; 7] = [0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_C2R_WSTR_7EDA2133B73B: [u16; 16] = [
    0x0044u16, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0020, 0x0047, 0x0061,
    0x0064, 0x0067, 0x0065, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_8081465998AC: [u16; 8] = [0x0053u16, 0x0074, 0x0061, 0x0072, 0x0074, 0x0075, 0x0070, 0x0000];
pub static RUSTCONV_C2R_WSTR_80CB8070C189: [u16; 21] = [
    0x0055u16, 0x0073, 0x0065, 0x0072, 0x0073, 0x004C, 0x0069, 0x0062, 0x0072, 0x0061,
    0x0072, 0x0069, 0x0065, 0x0073, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_8274397E0662: [u16; 6] = [0x0055u16, 0x0073, 0x0065, 0x0072, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_83FA33AA89C1: [u16; 31] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0047, 0x0061,
    0x006D, 0x0065, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_871AD58AD136: [u16; 10] = [0x0044u16, 0x006F, 0x0077, 0x006E, 0x006C, 0x006F, 0x0061, 0x0064, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_876AB51E9D00: [u16; 14] = [
    0x0041u16, 0x0070, 0x0070, 0x0044, 0x0061, 0x0074, 0x0061, 0x005C, 0x004C, 0x006F,
    0x0063, 0x0061, 0x006C, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_87FCD5F38FE8: [u16; 21] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0046, 0x0069, 0x006C, 0x0065,
    0x0073, 0x0044, 0x0069, 0x0072, 0x0020, 0x0028, 0x0078, 0x0038, 0x0036, 0x0029,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_882AD304D823: [u16; 8] = [0x0044u16, 0x0065, 0x0073, 0x006B, 0x0074, 0x006F, 0x0070, 0x0000];
pub static RUSTCONV_C2R_WSTR_8AACF01162D7: [u16; 16] = [
    0x0050u16, 0x0069, 0x0063, 0x0074, 0x0075, 0x0072, 0x0065, 0x0073, 0x004C, 0x0069,
    0x0062, 0x0072, 0x0061, 0x0072, 0x0079, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_8BA1B34CC968: [u16; 80] = [
    0x003Au16, 0x003A, 0x007B, 0x0030, 0x0033, 0x0031, 0x0045, 0x0034, 0x0038, 0x0032,
    0x0035, 0x002D, 0x0037, 0x0042, 0x0039, 0x0034, 0x002D, 0x0034, 0x0064, 0x0063,
    0x0033, 0x002D, 0x0042, 0x0031, 0x0033, 0x0031, 0x002D, 0x0045, 0x0039, 0x0034,
    0x0036, 0x0042, 0x0034, 0x0034, 0x0043, 0x0038, 0x0044, 0x0044, 0x0035, 0x007D,
    0x005C, 0x007B, 0x0034, 0x0039, 0x0031, 0x0045, 0x0039, 0x0032, 0x0032, 0x0046,
    0x002D, 0x0035, 0x0036, 0x0034, 0x0033, 0x002D, 0x0034, 0x0061, 0x0066, 0x0034,
    0x002D, 0x0041, 0x0037, 0x0045, 0x0042, 0x002D, 0x0034, 0x0045, 0x0037, 0x0041,
    0x0031, 0x0033, 0x0038, 0x0044, 0x0038, 0x0031, 0x0037, 0x0034, 0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_8D88634C40B7: [u16; 17] = [
    0x004Du16, 0x0079, 0x0043, 0x006F, 0x006D, 0x0070, 0x0075, 0x0074, 0x0065, 0x0072,
    0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_8E16DBEE43B3: [u16; 10] = [0x004Cu16, 0x0069, 0x0062, 0x0072, 0x0061, 0x0072, 0x0069, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_8FD320C89038: [u16; 28] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0049, 0x004E,
    0x0065, 0x0074, 0x0043, 0x0061, 0x0063, 0x0068, 0x0065, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_90A93CF43371: [u16; 8] = [0x0057u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_90A93DDEF055: [u16; 8] = [0x0041u16, 0x0070, 0x0070, 0x0044, 0x0061, 0x0074, 0x0061, 0x0000];
pub static RUSTCONV_C2R_WSTR_90DDC108F28B: [u16; 16] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0044, 0x006F, 0x0077, 0x006E,
    0x006C, 0x006F, 0x0061, 0x0064, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_9533B4059E17: [u16; 17] = [
    0x0055u16, 0x0073, 0x0065, 0x0072, 0x0050, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061,
    0x006D, 0x0046, 0x0069, 0x006C, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_968084D89199: [u16; 20] = [
    0x0050u16, 0x0069, 0x0063, 0x0074, 0x0075, 0x0072, 0x0065, 0x0073, 0x002E, 0x006C,
    0x0069, 0x0062, 0x0072, 0x0061, 0x0072, 0x0079, 0x002D, 0x006D, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_96B1F2CBD20A: [u16; 80] = [
    0x003Au16, 0x003A, 0x007B, 0x0035, 0x0039, 0x0030, 0x0033, 0x0031, 0x0061, 0x0034,
    0x0037, 0x002D, 0x0033, 0x0066, 0x0037, 0x0032, 0x002D, 0x0034, 0x0034, 0x0061,
    0x0037, 0x002D, 0x0038, 0x0039, 0x0063, 0x0035, 0x002D, 0x0035, 0x0035, 0x0039,
    0x0035, 0x0066, 0x0065, 0x0036, 0x0062, 0x0033, 0x0030, 0x0065, 0x0065, 0x007D,
    0x005C, 0x007B, 0x0035, 0x0036, 0x0037, 0x0038, 0x0034, 0x0038, 0x0035, 0x0034,
    0x002D, 0x0043, 0x0036, 0x0043, 0x0042, 0x002D, 0x0034, 0x0036, 0x0032, 0x0042,
    0x002D, 0x0038, 0x0031, 0x0036, 0x0039, 0x002D, 0x0038, 0x0038, 0x0045, 0x0033,
    0x0035, 0x0030, 0x0041, 0x0043, 0x0042, 0x0038, 0x0038, 0x0032, 0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_96ECBC222E74: [u16; 15] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0046, 0x0069, 0x006C, 0x0065,
    0x0073, 0x0044, 0x0069, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_98B419C79AB3: [u16; 28] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x004C, 0x0069,
    0x0062, 0x0072, 0x0061, 0x0072, 0x0069, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_9B9C327007E3: [u16; 20] = [
    0x004Eu16, 0x0065, 0x0074, 0x0077, 0x006F, 0x0072, 0x006B, 0x0050, 0x006C, 0x0061,
    0x0063, 0x0065, 0x0073, 0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_9BA95B7E12AB: [u16; 8] = [0x0048u16, 0x0069, 0x0073, 0x0074, 0x006F, 0x0072, 0x0079, 0x0000];
pub static RUSTCONV_C2R_WSTR_9EA403B29F21: [u16; 28] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0042, 0x0075,
    0x0072, 0x006E, 0x005C, 0x0042, 0x0075, 0x0072, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A1198E223AA8: [u16; 27] = [
    0x0043u16, 0x0068, 0x0061, 0x006E, 0x0067, 0x0065, 0x0052, 0x0065, 0x006D, 0x006F,
    0x0076, 0x0065, 0x0050, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0073,
    0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A12756A5B690: [u16; 17] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0020, 0x0054, 0x0065, 0x006D,
    0x0070, 0x006C, 0x0061, 0x0074, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A18703224550: [u16; 49] = [
    0x0073u16, 0x0068, 0x0065, 0x006C, 0x006C, 0x003A, 0x003A, 0x003A, 0x007B, 0x0038,
    0x0039, 0x0044, 0x0038, 0x0033, 0x0035, 0x0037, 0x0036, 0x002D, 0x0036, 0x0042,
    0x0044, 0x0031, 0x002D, 0x0034, 0x0043, 0x0038, 0x0036, 0x002D, 0x0039, 0x0034,
    0x0035, 0x0034, 0x002D, 0x0042, 0x0045, 0x0042, 0x0030, 0x0034, 0x0045, 0x0039,
    0x0034, 0x0043, 0x0038, 0x0031, 0x0039, 0x007D, 0x005C, 0x002A, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A203258DF0FE: [u16; 13] = [
    0x0053u16, 0x0061, 0x006D, 0x0070, 0x006C, 0x0065, 0x0056, 0x0069, 0x0064, 0x0065,
    0x006F, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A3A6F856704A: [u16; 28] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0054, 0x0065,
    0x006D, 0x0070, 0x006C, 0x0061, 0x0074, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A49BA47846AB: [u16; 18] = [
    0x0056u16, 0x0069, 0x0064, 0x0065, 0x006F, 0x0073, 0x002E, 0x006C, 0x0069, 0x0062,
    0x0072, 0x0061, 0x0072, 0x0079, 0x002D, 0x006D, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_A97B99E6AD32: [u16; 16] = [
    0x0050u16, 0x0075, 0x0062, 0x006C, 0x0069, 0x0063, 0x0047, 0x0061, 0x006D, 0x0065,
    0x0054, 0x0061, 0x0073, 0x006B, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_AC7BA079E6F5: [u16; 15] = [
    0x0043u16, 0x006F, 0x006E, 0x0066, 0x006C, 0x0069, 0x0063, 0x0074, 0x0046, 0x006F,
    0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_ACF637DA6F03: [u16; 17] = [
    0x0041u16, 0x0070, 0x0070, 0x0055, 0x0070, 0x0064, 0x0061, 0x0074, 0x0065, 0x0073,
    0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_AD7A66620F0B: [u16; 10] = [0x0050u16, 0x0072, 0x0069, 0x006E, 0x0074, 0x0048, 0x006F, 0x006F, 0x0064, 0x0000];
pub static RUSTCONV_C2R_WSTR_AE283F456730: [u16; 12] = [
    0x0055u16, 0x0073, 0x0065, 0x0072, 0x0020, 0x0050, 0x0069, 0x006E, 0x006E, 0x0065,
    0x0064, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_AED96680922E: [u16; 80] = [
    0x003Au16, 0x003A, 0x007B, 0x0035, 0x0039, 0x0030, 0x0033, 0x0031, 0x0061, 0x0034,
    0x0037, 0x002D, 0x0033, 0x0066, 0x0037, 0x0032, 0x002D, 0x0034, 0x0034, 0x0061,
    0x0037, 0x002D, 0x0038, 0x0039, 0x0063, 0x0035, 0x002D, 0x0035, 0x0035, 0x0039,
    0x0035, 0x0066, 0x0065, 0x0036, 0x0062, 0x0033, 0x0030, 0x0065, 0x0065, 0x007D,
    0x005C, 0x007B, 0x0033, 0x0033, 0x0045, 0x0032, 0x0038, 0x0031, 0x0033, 0x0030,
    0x002D, 0x0034, 0x0045, 0x0031, 0x0045, 0x002D, 0x0034, 0x0036, 0x0037, 0x0036,
    0x002D, 0x0038, 0x0033, 0x0035, 0x0041, 0x002D, 0x0039, 0x0038, 0x0033, 0x0039,
    0x0035, 0x0043, 0x0033, 0x0042, 0x0043, 0x0033, 0x0042, 0x0042, 0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_AF7E499ED5BD: [u16; 17] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0020, 0x0044, 0x006F, 0x0063,
    0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_B02354C654AE: [u16; 7] = [0x0050u16, 0x0075, 0x0062, 0x006C, 0x0069, 0x0063, 0x0000];
pub static RUSTCONV_C2R_WSTR_B214D41738DD: [u16; 124] = [
    0x003Au16, 0x003A, 0x007B, 0x0032, 0x0031, 0x0045, 0x0043, 0x0032, 0x0030, 0x0032,
    0x0030, 0x002D, 0x0033, 0x0041, 0x0045, 0x0041, 0x002D, 0x0031, 0x0030, 0x0036,
    0x0039, 0x002D, 0x0041, 0x0032, 0x0044, 0x0044, 0x002D, 0x0030, 0x0038, 0x0030,
    0x0030, 0x0032, 0x0042, 0x0033, 0x0030, 0x0033, 0x0030, 0x0039, 0x0044, 0x007D,
    0x005C, 0x003A, 0x003A, 0x007B, 0x0039, 0x0043, 0x0037, 0x0033, 0x0046, 0x0035,
    0x0045, 0x0035, 0x002D, 0x0037, 0x0041, 0x0045, 0x0037, 0x002D, 0x0034, 0x0045,
    0x0033, 0x0032, 0x002D, 0x0041, 0x0038, 0x0045, 0x0038, 0x002D, 0x0038, 0x0044,
    0x0032, 0x0033, 0x0042, 0x0038, 0x0035, 0x0032, 0x0035, 0x0035, 0x0042, 0x0046,
    0x007D, 0x005C, 0x003A, 0x003A, 0x007B, 0x0046, 0x0031, 0x0033, 0x0039, 0x0030,
    0x0041, 0x0039, 0x0041, 0x002D, 0x0041, 0x0033, 0x0046, 0x0034, 0x002D, 0x0034,
    0x0045, 0x0035, 0x0044, 0x002D, 0x0039, 0x0043, 0x0035, 0x0046, 0x002D, 0x0039,
    0x0038, 0x0046, 0x0033, 0x0042, 0x0044, 0x0038, 0x0044, 0x0039, 0x0033, 0x0035,
    0x0043, 0x007D, 0x002C, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_B2DF2E7E6767: [u16; 15] = [
    0x0049u16, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0046, 0x006F,
    0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_B374A7F102C1: [u16; 6] = [0x004Du16, 0x0075, 0x0073, 0x0069, 0x0063, 0x0000];
pub static RUSTCONV_C2R_WSTR_B3C6F1AAEA96: [u16; 80] = [
    0x003Au16, 0x003A, 0x007B, 0x0030, 0x0033, 0x0031, 0x0045, 0x0034, 0x0038, 0x0032,
    0x0035, 0x002D, 0x0037, 0x0042, 0x0039, 0x0034, 0x002D, 0x0034, 0x0064, 0x0063,
    0x0033, 0x002D, 0x0042, 0x0031, 0x0033, 0x0031, 0x002D, 0x0045, 0x0039, 0x0034,
    0x0036, 0x0042, 0x0034, 0x0034, 0x0043, 0x0038, 0x0044, 0x0044, 0x0035, 0x007D,
    0x005C, 0x007B, 0x0041, 0x0039, 0x0039, 0x0030, 0x0041, 0x0045, 0x0039, 0x0046,
    0x002D, 0x0041, 0x0030, 0x0033, 0x0042, 0x002D, 0x0034, 0x0065, 0x0038, 0x0030,
    0x002D, 0x0039, 0x0034, 0x0042, 0x0043, 0x002D, 0x0039, 0x0039, 0x0031, 0x0032,
    0x0044, 0x0037, 0x0035, 0x0030, 0x0034, 0x0031, 0x0030, 0x0034, 0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_B49CBD786B39: [u16; 41] = [
    0x003Au16, 0x003A, 0x007B, 0x0036, 0x0034, 0x0035, 0x0046, 0x0046, 0x0030, 0x0034,
    0x0030, 0x002D, 0x0035, 0x0030, 0x0038, 0x0031, 0x002D, 0x0031, 0x0030, 0x0031,
    0x0042, 0x002D, 0x0039, 0x0046, 0x0030, 0x0038, 0x002D, 0x0030, 0x0030, 0x0041,
    0x0041, 0x0030, 0x0030, 0x0032, 0x0046, 0x0039, 0x0035, 0x0034, 0x0045, 0x007D,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_B5585299A81C: [u16; 11] = [
    0x0043u16, 0x0044, 0x0020, 0x0042, 0x0075, 0x0072, 0x006E, 0x0069, 0x006E, 0x0067,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_B632D5BF77F0: [u16; 17] = [
    0x0053u16, 0x0079, 0x006E, 0x0063, 0x0043, 0x0065, 0x006E, 0x0074, 0x0065, 0x0072,
    0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_B8EAE471DBC0: [u16; 15] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0050, 0x0069, 0x0063, 0x0074,
    0x0075, 0x0072, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_BB64AB42FEB6: [u16; 9] = [0x0053u16, 0x0065, 0x0061, 0x0072, 0x0063, 0x0068, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_BD1FA54911E5: [u16; 18] = [
    0x0052u16, 0x0065, 0x0063, 0x006F, 0x0072, 0x0064, 0x0065, 0x0064, 0x0054, 0x0056,
    0x004C, 0x0069, 0x0062, 0x0072, 0x0061, 0x0072, 0x0079, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_BD5CC97BDEFA: [u16; 8] = [0x0053u16, 0x0074, 0x0061, 0x0072, 0x0074, 0x0055, 0x0070, 0x0000];
pub static RUSTCONV_C2R_WSTR_BF9701B72A32: [u16; 30] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0049, 0x004E,
    0x0065, 0x0074, 0x0043, 0x006F, 0x006F, 0x006B, 0x0069, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_C25883F11519: [u16; 8] = [0x0043u16, 0x006F, 0x006F, 0x006B, 0x0069, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_C2DD3C630792: [u16; 23] = [
    0x0055u16, 0x0073, 0x0065, 0x0072, 0x0050, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061,
    0x006D, 0x0046, 0x0069, 0x006C, 0x0065, 0x0073, 0x0043, 0x006F, 0x006D, 0x006D,
    0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_C3A5277FA881: [u16; 41] = [
    0x003Au16, 0x003A, 0x007B, 0x0039, 0x0033, 0x0034, 0x0033, 0x0038, 0x0031, 0x0032,
    0x0065, 0x002D, 0x0031, 0x0063, 0x0033, 0x0037, 0x002D, 0x0034, 0x0061, 0x0034,
    0x0039, 0x002D, 0x0061, 0x0031, 0x0032, 0x0065, 0x002D, 0x0034, 0x0062, 0x0032,
    0x0064, 0x0038, 0x0031, 0x0030, 0x0064, 0x0039, 0x0035, 0x0036, 0x0062, 0x007D,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_C46288055895: [u16; 18] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0020, 0x0053, 0x0074, 0x0061,
    0x0072, 0x0074, 0x0020, 0x004D, 0x0065, 0x006E, 0x0075, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_C4D8B7420C89: [u16; 17] = [
    0x0041u16, 0x0070, 0x0070, 0x0044, 0x0061, 0x0074, 0x0061, 0x0044, 0x006F, 0x0063,
    0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_C6FBCBD47627: [u16; 16] = [
    0x0050u16, 0x0075, 0x0062, 0x006C, 0x0069, 0x0063, 0x004C, 0x0069, 0x0062, 0x0072,
    0x0061, 0x0072, 0x0069, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_C732B722FD3B: [u16; 6] = [0x0043u16, 0x0061, 0x0063, 0x0068, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_C79704442F74: [u16; 13] = [
    0x0051u16, 0x0075, 0x0069, 0x0063, 0x006B, 0x0020, 0x004C, 0x0061, 0x0075, 0x006E,
    0x0063, 0x0068, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_C7ED65BC07B7: [u16; 41] = [
    0x003Au16, 0x003A, 0x007B, 0x0042, 0x0034, 0x0046, 0x0042, 0x0033, 0x0046, 0x0039,
    0x0038, 0x002D, 0x0043, 0x0031, 0x0045, 0x0041, 0x002D, 0x0034, 0x0032, 0x0038,
    0x0064, 0x002D, 0x0041, 0x0037, 0x0038, 0x0041, 0x002D, 0x0044, 0x0031, 0x0046,
    0x0035, 0x0036, 0x0035, 0x0039, 0x0043, 0x0042, 0x0041, 0x0039, 0x0033, 0x007D,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_C936F277CDE4: [u16; 80] = [
    0x003Au16, 0x003A, 0x007B, 0x0035, 0x0039, 0x0030, 0x0033, 0x0031, 0x0061, 0x0034,
    0x0037, 0x002D, 0x0033, 0x0066, 0x0037, 0x0032, 0x002D, 0x0034, 0x0034, 0x0061,
    0x0037, 0x002D, 0x0038, 0x0039, 0x0063, 0x0035, 0x002D, 0x0035, 0x0035, 0x0039,
    0x0035, 0x0066, 0x0065, 0x0036, 0x0062, 0x0033, 0x0030, 0x0065, 0x0065, 0x007D,
    0x005C, 0x007B, 0x0031, 0x0038, 0x0039, 0x0038, 0x0039, 0x0042, 0x0031, 0x0044,
    0x002D, 0x0039, 0x0039, 0x0042, 0x0035, 0x002D, 0x0034, 0x0035, 0x0035, 0x0042,
    0x002D, 0x0038, 0x0034, 0x0031, 0x0043, 0x002D, 0x0041, 0x0042, 0x0037, 0x0043,
    0x0037, 0x0034, 0x0045, 0x0034, 0x0044, 0x0044, 0x0046, 0x0043, 0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_CB8BDCA36845: [u16; 27] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0020, 0x0046, 0x0069,
    0x006C, 0x0065, 0x0073, 0x005C, 0x0043, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E,
    0x0020, 0x0046, 0x0069, 0x006C, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_CBD223E36F0B: [u16; 20] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0020, 0x0046, 0x0069,
    0x006C, 0x0065, 0x0073, 0x0020, 0x0028, 0x0078, 0x0038, 0x0036, 0x0029, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_CC0EA7704660: [u16; 7] = [0x0056u16, 0x0069, 0x0064, 0x0065, 0x006F, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_CD7EB1CDABC1: [u16; 21] = [
    0x0049u16, 0x006D, 0x0070, 0x006C, 0x0069, 0x0063, 0x0069, 0x0074, 0x0041, 0x0070,
    0x0070, 0x0053, 0x0068, 0x006F, 0x0072, 0x0074, 0x0063, 0x0075, 0x0074, 0x0073,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_D1B7E90CA3C7: [u16; 28] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0020, 0x0041, 0x0064, 0x006D,
    0x0069, 0x006E, 0x0069, 0x0073, 0x0074, 0x0072, 0x0061, 0x0074, 0x0069, 0x0076,
    0x0065, 0x0020, 0x0054, 0x006F, 0x006F, 0x006C, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_D3315A4E1404: [u16; 9] = [0x0043u16, 0x006F, 0x006E, 0x0074, 0x0061, 0x0063, 0x0074, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_D481703558F9: [u16; 82] = [
    0x003Au16, 0x003A, 0x007B, 0x0032, 0x0031, 0x0045, 0x0043, 0x0032, 0x0030, 0x0032,
    0x0030, 0x002D, 0x0033, 0x0041, 0x0045, 0x0041, 0x002D, 0x0031, 0x0030, 0x0036,
    0x0039, 0x002D, 0x0041, 0x0032, 0x0044, 0x0044, 0x002D, 0x0030, 0x0038, 0x0030,
    0x0030, 0x0032, 0x0042, 0x0033, 0x0030, 0x0033, 0x0030, 0x0039, 0x0044, 0x007D,
    0x005C, 0x003A, 0x003A, 0x007B, 0x0039, 0x0043, 0x0037, 0x0033, 0x0046, 0x0035,
    0x0045, 0x0035, 0x002D, 0x0037, 0x0041, 0x0045, 0x0037, 0x002D, 0x0034, 0x0045,
    0x0033, 0x0032, 0x002D, 0x0041, 0x0038, 0x0045, 0x0038, 0x002D, 0x0038, 0x0044,
    0x0032, 0x0033, 0x0042, 0x0038, 0x0035, 0x0032, 0x0035, 0x0035, 0x0042, 0x0046,
    0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_D7065BC9766D: [u16; 17] = [
    0x0052u16, 0x0065, 0x0063, 0x0079, 0x0063, 0x006C, 0x0065, 0x0042, 0x0069, 0x006E,
    0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_D834667DFA81: [u16; 80] = [
    0x003Au16, 0x003A, 0x007B, 0x0035, 0x0039, 0x0030, 0x0033, 0x0031, 0x0061, 0x0034,
    0x0037, 0x002D, 0x0033, 0x0066, 0x0037, 0x0032, 0x002D, 0x0034, 0x0034, 0x0061,
    0x0037, 0x002D, 0x0038, 0x0039, 0x0063, 0x0035, 0x002D, 0x0035, 0x0035, 0x0039,
    0x0035, 0x0066, 0x0065, 0x0036, 0x0062, 0x0033, 0x0030, 0x0065, 0x0065, 0x007D,
    0x005C, 0x007B, 0x0062, 0x0066, 0x0062, 0x0039, 0x0064, 0x0035, 0x0065, 0x0030,
    0x002D, 0x0063, 0x0036, 0x0061, 0x0039, 0x002D, 0x0034, 0x0030, 0x0034, 0x0063,
    0x002D, 0x0062, 0x0032, 0x0062, 0x0032, 0x002D, 0x0061, 0x0065, 0x0036, 0x0064,
    0x0062, 0x0036, 0x0061, 0x0066, 0x0034, 0x0039, 0x0036, 0x0038, 0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_D8FBF40FEF8C: [u16; 7] = [0x0052u16, 0x0065, 0x0063, 0x0065, 0x006E, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_DD43030B19E6: [u16; 12] = [
    0x0053u16, 0x0061, 0x006D, 0x0070, 0x006C, 0x0065, 0x004D, 0x0075, 0x0073, 0x0069,
    0x0063, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_E08CD62482CF: [u16; 14] = [
    0x0053u16, 0x0061, 0x006D, 0x0070, 0x006C, 0x0065, 0x0020, 0x0056, 0x0069, 0x0064,
    0x0065, 0x006F, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_E61AA1B7E3E6: [u16; 17] = [
    0x0053u16, 0x0065, 0x0061, 0x0072, 0x0063, 0x0068, 0x0048, 0x006F, 0x006D, 0x0065,
    0x0046, 0x006F, 0x006C, 0x0064, 0x0065, 0x0072, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_E687C618B0B3: [u16; 22] = [
    0x0052u16, 0x0065, 0x0063, 0x006F, 0x0072, 0x0064, 0x0065, 0x0064, 0x0054, 0x0056,
    0x002E, 0x006C, 0x0069, 0x0062, 0x0072, 0x0061, 0x0072, 0x0079, 0x002D, 0x006D,
    0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_E93F64359204: [u16; 8] = [0x0050u16, 0x0072, 0x006F, 0x0066, 0x0069, 0x006C, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_E9A72DDF42EB: [u16; 7] = [0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0000];
pub static RUSTCONV_C2R_WSTR_EC8817F375D6: [u16; 41] = [
    0x003Au16, 0x003A, 0x007B, 0x0034, 0x0033, 0x0033, 0x0036, 0x0061, 0x0035, 0x0034,
    0x0064, 0x002D, 0x0030, 0x0033, 0x0038, 0x0062, 0x002D, 0x0034, 0x0036, 0x0038,
    0x0035, 0x002D, 0x0061, 0x0062, 0x0030, 0x0032, 0x002D, 0x0039, 0x0039, 0x0062,
    0x0062, 0x0035, 0x0032, 0x0064, 0x0033, 0x0066, 0x0062, 0x0038, 0x0062, 0x007D,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_EC8BC8FF51AA: [u16; 10] = [0x0052u16, 0x0065, 0x0073, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_ECAE79F7CE7F: [u16; 9] = [0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_ECBD35019CB0: [u16; 12] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0056, 0x0069, 0x0064, 0x0065,
    0x006F, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_ED33297FA10B: [u16; 17] = [
    0x0044u16, 0x006F, 0x0063, 0x0075, 0x006D, 0x0065, 0x006E, 0x0074, 0x0073, 0x004C,
    0x0069, 0x0062, 0x0072, 0x0061, 0x0072, 0x0079, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_ED70032635FA: [u16; 28] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0052, 0x0069,
    0x006E, 0x0067, 0x0074, 0x006F, 0x006E, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_EE5AD27E795C: [u16; 43] = [
    0x003Au16, 0x003A, 0x007B, 0x0032, 0x0036, 0x0045, 0x0045, 0x0030, 0x0036, 0x0036,
    0x0038, 0x002D, 0x0041, 0x0030, 0x0030, 0x0041, 0x002D, 0x0034, 0x0034, 0x0044,
    0x0037, 0x002D, 0x0039, 0x0033, 0x0037, 0x0031, 0x002D, 0x0042, 0x0045, 0x0042,
    0x0030, 0x0036, 0x0034, 0x0043, 0x0039, 0x0038, 0x0036, 0x0038, 0x0033, 0x007D,
    0x005C, 0x0030, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_EECD4B29D6EA: [u16; 16] = [
    0x004Fu16, 0x0072, 0x0069, 0x0067, 0x0069, 0x006E, 0x0061, 0x006C, 0x0020, 0x0049,
    0x006D, 0x0061, 0x0067, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_EF5770EE873D: [u16; 36] = [
    0x004Du16, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C,
    0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x004E, 0x0065,
    0x0074, 0x0077, 0x006F, 0x0072, 0x006B, 0x0020, 0x0053, 0x0068, 0x006F, 0x0072,
    0x0074, 0x0063, 0x0075, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F000E772955D: [u16; 12] = [
    0x0053u16, 0x0061, 0x0076, 0x0065, 0x0064, 0x0020, 0x0047, 0x0061, 0x006D, 0x0065,
    0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F28549E63F1A: [u16; 80] = [
    0x003Au16, 0x003A, 0x007B, 0x0035, 0x0039, 0x0030, 0x0033, 0x0031, 0x0061, 0x0034,
    0x0037, 0x002D, 0x0033, 0x0066, 0x0037, 0x0032, 0x002D, 0x0034, 0x0034, 0x0061,
    0x0037, 0x002D, 0x0038, 0x0039, 0x0063, 0x0035, 0x002D, 0x0035, 0x0035, 0x0039,
    0x0035, 0x0066, 0x0065, 0x0036, 0x0062, 0x0033, 0x0030, 0x0065, 0x0065, 0x007D,
    0x005C, 0x007B, 0x0034, 0x0043, 0x0035, 0x0043, 0x0033, 0x0032, 0x0046, 0x0046,
    0x002D, 0x0042, 0x0042, 0x0039, 0x0044, 0x002D, 0x0034, 0x0033, 0x0062, 0x0030,
    0x002D, 0x0042, 0x0035, 0x0042, 0x0034, 0x002D, 0x0032, 0x0044, 0x0037, 0x0032,
    0x0045, 0x0035, 0x0034, 0x0045, 0x0041, 0x0041, 0x0041, 0x0034, 0x007D, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F4C30E4FE8E2: [u16; 12] = [
    0x0043u16, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x004D, 0x0075, 0x0073, 0x0069,
    0x0063, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F5351FFE9E2D: [u16; 13] = [
    0x0053u16, 0x0061, 0x006D, 0x0070, 0x006C, 0x0065, 0x0020, 0x004D, 0x0075, 0x0073,
    0x0069, 0x0063, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F5DE38387901: [u16; 16] = [
    0x004Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0041, 0x0070, 0x0070, 0x0044, 0x0061,
    0x0074, 0x0061, 0x004C, 0x006F, 0x0077, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F63230D44CAC: [u16; 22] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0046, 0x0069, 0x006C,
    0x0065, 0x0073, 0x0043, 0x006F, 0x006D, 0x006D, 0x006F, 0x006E, 0x0058, 0x0036,
    0x0034, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F6D6F1BDEBDE: [u16; 41] = [
    0x003Au16, 0x003A, 0x007B, 0x0038, 0x0037, 0x0031, 0x0043, 0x0035, 0x0033, 0x0038,
    0x0030, 0x002D, 0x0034, 0x0032, 0x0041, 0x0030, 0x002D, 0x0031, 0x0030, 0x0036,
    0x0039, 0x002D, 0x0041, 0x0032, 0x0045, 0x0041, 0x002D, 0x0030, 0x0038, 0x0030,
    0x0030, 0x0032, 0x0042, 0x0033, 0x0030, 0x0033, 0x0030, 0x0039, 0x0044, 0x007D,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_F7C8308ED73B: [u16; 41] = [
    0x003Au16, 0x003A, 0x007B, 0x0030, 0x0033, 0x0031, 0x0045, 0x0034, 0x0038, 0x0032,
    0x0035, 0x002D, 0x0037, 0x0042, 0x0039, 0x0034, 0x002D, 0x0034, 0x0064, 0x0063,
    0x0033, 0x002D, 0x0042, 0x0031, 0x0033, 0x0031, 0x002D, 0x0045, 0x0039, 0x0034,
    0x0036, 0x0042, 0x0034, 0x0034, 0x0043, 0x0038, 0x0044, 0x0044, 0x0035, 0x007D,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_F840BA8F661A: [u16; 14] = [
    0x0050u16, 0x0072, 0x006F, 0x0067, 0x0072, 0x0061, 0x006D, 0x0020, 0x0046, 0x0069,
    0x006C, 0x0065, 0x0073, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_FF2F9A509574: [u16; 17] = [
    0x004Du16, 0x0075, 0x0073, 0x0069, 0x0063, 0x002E, 0x006C, 0x0069, 0x0062, 0x0072,
    0x0061, 0x0072, 0x0079, 0x002D, 0x006D, 0x0073, 0x0000,
];

static mut is_win64: BOOL = (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize
    > ::core::mem::size_of::<::core::ffi::c_int>() as usize)
    as ::core::ffi::c_int;

static mut CSIDL_Data: [CSIDL_DATA; 118] =
    [
        CSIDL_DATA {
            id: &raw const FOLDERID_Desktop,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_882AD304D823.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_882AD304D823.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: RUSTCONV_C2R_WSTR_882AD304D823.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_InternetFolder,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_B2DF2E7E6767.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_F6D6F1BDEBDE.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Programs,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_ECAE79F7CE7F.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_ECAE79F7CE7F.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_StartMenu,
            path: RUSTCONV_C2R_WSTR_ECAE79F7CE7F.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ControlPanelFolder,
            r#type: CSIDL_Type_SystemPath,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_0F0B22C1B799.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: RUSTCONV_C2R_WSTR_385883E6D98B.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_EE5AD27E795C.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_CONTROL_PANEL as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_PrintersFolder,
            r#type: CSIDL_Type_SystemPath,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_160D231C789A.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_613DCCAEC2ED.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_PRINTERS_FOLDER as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Documents,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_11673FD50045.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_11673FD50045.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_7DD350FE0D9B.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_755493341BF4.as_ptr() as *const WCHAR,
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: (KFDF_ROAMABLE as ::core::ffi::c_int
                | KFDF_PRECREATE as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_MY_DOCUMENTS as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Favorites,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_7D090CD49D88.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_7D090CD49D88.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: RUSTCONV_C2R_WSTR_7D090CD49D88.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: (KFDF_ROAMABLE as ::core::ffi::c_int
                | KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_PUBLISHEXPANDEDPATH as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_FAVORITES as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Startup,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_BD5CC97BDEFA.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_8081465998AC.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Programs,
            path: RUSTCONV_C2R_WSTR_BD5CC97BDEFA.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Recent,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_D8FBF40FEF8C.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_D8FBF40FEF8C.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_RoamingAppData,
            path: RUSTCONV_C2R_WSTR_55F2CFDC6531.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_RECENT_DOCUMENTS as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SendTo,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_66541C0AC987.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_66541C0AC987.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_RoamingAppData,
            path: RUSTCONV_C2R_WSTR_42D6A5898486.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_RecycleBinFolder,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_D7065BC9766D.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_B49CBD786B39.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_StartMenu,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_39ECDE523F10.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_39ECDE523F10.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_RoamingAppData,
            path: RUSTCONV_C2R_WSTR_40FA6F912E33.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_TSKBAR_STARTMENU as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const GUID_NULL,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: 0 as KF_CATEGORY,
            name: ::core::ptr::null::<WCHAR>(),
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_MY_DOCUMENTS as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Music,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_0ED6AC942090.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_0ED6AC942090.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_B374A7F102C1.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_1EFC5B09B7E8.as_ptr() as *const WCHAR,
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: (KFDF_ROAMABLE as ::core::ffi::c_int
                | KFDF_PRECREATE as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_MY_MUSIC as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Videos,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_4EB9978A3637.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_03AADE0086BA.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_CC0EA7704660.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_C936F277CDE4.as_ptr() as *const WCHAR,
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: (KFDF_ROAMABLE as ::core::ffi::c_int
                | KFDF_PRECREATE as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_MY_MOVIES as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const GUID_NULL,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: 0 as KF_CATEGORY,
            name: ::core::ptr::null::<WCHAR>(),
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Desktop,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_882AD304D823.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_882AD304D823.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_882AD304D823.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: (KFDF_ROAMABLE as ::core::ffi::c_int
                | KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_PUBLISHEXPANDEDPATH as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0 as INT,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ComputerFolder,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_8D88634C40B7.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_3937758B1EBC.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_COMPUTER_FOLDER as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_NetworkFolder,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_9B9C327007E3.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_542DE856A43D.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_NETWORK_FOLDER as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_NetHood,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_0C0109F34C1F.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_0C0109F34C1F.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_RoamingAppData,
            path: RUSTCONV_C2R_WSTR_EF5770EE873D.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_NETWORK as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Fonts,
            r#type: CSIDL_Type_WindowsPath,
            value: RUSTCONV_C2R_WSTR_1301BC19A359.as_ptr() as *const WCHAR,
            def_path: RUSTCONV_C2R_WSTR_1301BC19A359.as_ptr() as *const WCHAR,
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_1301BC19A359.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Windows,
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: &raw const FOLDERID_Windows,
            nShell32IconIndex: (-(IDI_SHELL_FONTS_FOLDER as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Templates,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_7A47CA94B9CC.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_7A47CA94B9CC.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_RoamingAppData,
            path: RUSTCONV_C2R_WSTR_A3A6F856704A.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_CommonStartMenu,
            r#type: CSIDL_Type_ProgramData,
            value: RUSTCONV_C2R_WSTR_C46288055895.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_C46288055895.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_ProgramData,
            path: RUSTCONV_C2R_WSTR_40FA6F912E33.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_TSKBAR_STARTMENU as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_CommonPrograms,
            r#type: CSIDL_Type_ProgramData,
            value: RUSTCONV_C2R_WSTR_3CDA2BC6D89C.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_3CDA2BC6D89C.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_CommonStartMenu,
            path: RUSTCONV_C2R_WSTR_ECAE79F7CE7F.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_CommonStartup,
            r#type: CSIDL_Type_ProgramData,
            value: RUSTCONV_C2R_WSTR_5804B52F7D75.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_2C9147A19CF9.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_CommonPrograms,
            path: RUSTCONV_C2R_WSTR_BD5CC97BDEFA.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_PublicDesktop,
            r#type: CSIDL_Type_AllUsers,
            value: RUSTCONV_C2R_WSTR_3538E4B8F2B1.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_3538E4B8F2B1.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Public,
            path: RUSTCONV_C2R_WSTR_882AD304D823.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: (FILE_ATTRIBUTE_READONLY | FILE_ATTRIBUTE_HIDDEN) as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_RoamingAppData,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_90A93DDEF055.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_90A93DDEF055.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_0B704D722FBD.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_PrintHood,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_AD7A66620F0B.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_AD7A66620F0B.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_RoamingAppData,
            path: RUSTCONV_C2R_WSTR_74B5C3A2533B.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_PRINTERS_FOLDER as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_LocalAppData,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_3EFC7EE3679B.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_3EFC7EE3679B.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_876AB51E9D00.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: (KFDF_LOCAL_REDIRECT_ONLY as ::core::ffi::c_int
                | KFDF_PUBLISHEXPANDEDPATH as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const GUID_NULL,
            r#type: CSIDL_Type_NonExistent,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: 0 as KF_CATEGORY,
            name: ::core::ptr::null::<WCHAR>(),
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const GUID_NULL,
            r#type: CSIDL_Type_NonExistent,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: 0 as KF_CATEGORY,
            name: ::core::ptr::null::<WCHAR>(),
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Favorites,
            r#type: CSIDL_Type_AllUsers,
            value: RUSTCONV_C2R_WSTR_1F3FAC60445B.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_7D090CD49D88.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_7D090CD49D88.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: (KFDF_ROAMABLE as ::core::ffi::c_int
                | KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_PUBLISHEXPANDEDPATH as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_FAVORITES as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_InternetCache,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_C732B722FD3B.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_C732B722FD3B.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_LocalAppData,
            path: RUSTCONV_C2R_WSTR_8FD320C89038.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: KFDF_LOCAL_REDIRECT_ONLY,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Cookies,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_C25883F11519.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_C25883F11519.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_LocalAppData,
            path: RUSTCONV_C2R_WSTR_BF9701B72A32.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_History,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_9BA95B7E12AB.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_9BA95B7E12AB.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_LocalAppData,
            path: RUSTCONV_C2R_WSTR_4A74B7D58DE4.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: KFDF_LOCAL_REDIRECT_ONLY,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ProgramData,
            r#type: CSIDL_Type_ProgramData,
            value: RUSTCONV_C2R_WSTR_3AC0AD5FE540.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_3AC0AD5FE540.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Windows,
            r#type: CSIDL_Type_WindowsPath,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_90A93CF43371.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_System,
            r#type: CSIDL_Type_SystemPath,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_E9A72DDF42EB.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ProgramFiles,
            r#type: CSIDL_Type_CurrVer,
            value: RUSTCONV_C2R_WSTR_5926D68261C3.as_ptr() as *const WCHAR,
            def_path: RUSTCONV_C2R_WSTR_F840BA8F661A.as_ptr() as *const WCHAR,
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_3BA145761959.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Pictures,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_625FF436E55B.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_625FF436E55B.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_6AEE32C584E5.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_AED96680922E.as_ptr() as *const WCHAR,
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: (KFDF_ROAMABLE as ::core::ffi::c_int
                | KFDF_PRECREATE as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_MY_PICTURES as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Profile,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_E93F64359204.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SystemX86,
            r#type: CSIDL_Type_SystemX86Path,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_226DAD948E43.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_SYSTEM_GEAR as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ProgramFilesX86,
            r#type: CSIDL_Type_CurrVer,
            value: RUSTCONV_C2R_WSTR_7BD71B7E353E.as_ptr() as *const WCHAR,
            def_path: RUSTCONV_C2R_WSTR_CBD223E36F0B.as_ptr() as *const WCHAR,
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_0ED8D5CA999D.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ProgramFilesCommon,
            r#type: CSIDL_Type_CurrVer,
            value: RUSTCONV_C2R_WSTR_96ECBC222E74.as_ptr() as *const WCHAR,
            def_path: RUSTCONV_C2R_WSTR_CB8BDCA36845.as_ptr() as *const WCHAR,
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_1B220AD077A8.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ProgramFilesCommonX86,
            r#type: CSIDL_Type_CurrVer,
            value: RUSTCONV_C2R_WSTR_87FCD5F38FE8.as_ptr() as *const WCHAR,
            def_path: RUSTCONV_C2R_WSTR_5C8D7D3A3E3A.as_ptr() as *const WCHAR,
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_2AB4B2FEB5AE.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_CommonTemplates,
            r#type: CSIDL_Type_ProgramData,
            value: RUSTCONV_C2R_WSTR_A12756A5B690.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_A12756A5B690.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_ProgramData,
            path: RUSTCONV_C2R_WSTR_A3A6F856704A.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_PublicDocuments,
            r#type: CSIDL_Type_AllUsers,
            value: RUSTCONV_C2R_WSTR_AF7E499ED5BD.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_AF7E499ED5BD.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Public,
            path: RUSTCONV_C2R_WSTR_7DD350FE0D9B.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_MY_DOCUMENTS as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_CommonAdminTools,
            r#type: CSIDL_Type_ProgramData,
            value: RUSTCONV_C2R_WSTR_D1B7E90CA3C7.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_D1B7E90CA3C7.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_CommonPrograms,
            path: RUSTCONV_C2R_WSTR_0B0E2E22945D.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_AdminTools,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_0B0E2E22945D.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_0B0E2E22945D.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Programs,
            path: RUSTCONV_C2R_WSTR_0B0E2E22945D.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ConnectionsFolder,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_1CCAFF8D3A50.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: RUSTCONV_C2R_WSTR_0B0E2E22945D.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_37ED4D93E85D.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const GUID_NULL,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: 0 as KF_CATEGORY,
            name: ::core::ptr::null::<WCHAR>(),
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const GUID_NULL,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: 0 as KF_CATEGORY,
            name: ::core::ptr::null::<WCHAR>(),
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const GUID_NULL,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: 0 as KF_CATEGORY,
            name: ::core::ptr::null::<WCHAR>(),
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_PublicMusic,
            r#type: CSIDL_Type_AllUsers,
            value: RUSTCONV_C2R_WSTR_F4C30E4FE8E2.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_F4C30E4FE8E2.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Public,
            path: RUSTCONV_C2R_WSTR_B374A7F102C1.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_MY_MUSIC as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_PublicPictures,
            r#type: CSIDL_Type_AllUsers,
            value: RUSTCONV_C2R_WSTR_B8EAE471DBC0.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_B8EAE471DBC0.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Public,
            path: RUSTCONV_C2R_WSTR_6AEE32C584E5.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_MY_PICTURES as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_PublicVideos,
            r#type: CSIDL_Type_AllUsers,
            value: RUSTCONV_C2R_WSTR_ECBD35019CB0.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_ECBD35019CB0.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Public,
            path: RUSTCONV_C2R_WSTR_CC0EA7704660.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: (-(IDI_SHELL_MY_MOVIES as i32)) as i32,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ResourceDir,
            r#type: CSIDL_Type_WindowsPath,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: RUSTCONV_C2R_WSTR_EC8BC8FF51AA.as_ptr() as *const WCHAR,
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_12C51E801500.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_LocalizedResourcesDir,
            r#type: CSIDL_Type_NonExistent,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_2A4A69D98BBA.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_CommonOEMLinks,
            r#type: CSIDL_Type_ProgramData,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_014090555272.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_ProgramData,
            path: RUSTCONV_C2R_WSTR_014090555272.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_CDBurning,
            r#type: CSIDL_Type_User,
            value: RUSTCONV_C2R_WSTR_B5585299A81C.as_ptr() as *const WCHAR,
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_B5585299A81C.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_LocalAppData,
            path: RUSTCONV_C2R_WSTR_9EA403B29F21.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_LOCAL_REDIRECT_ONLY,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const GUID_NULL,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: 0 as KF_CATEGORY,
            name: ::core::ptr::null::<WCHAR>(),
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const GUID_NULL,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: 0 as KF_CATEGORY,
            name: ::core::ptr::null::<WCHAR>(),
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const GUID_NULL,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: 0 as KF_CATEGORY,
            name: ::core::ptr::null::<WCHAR>(),
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_AddNewPrograms,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_7CD74E877CFF.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_1DC3471BA0AE.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_AppUpdates,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_ACF637DA6F03.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_662FBCFF54BA.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ChangeRemovePrograms,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_A1198E223AA8.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_4C47AB5118F7.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ConflictFolder,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_AC7BA079E6F5.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_7D29A8C770CA.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Contacts,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_D3315A4E1404.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_D3315A4E1404.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_96B1F2CBD20A.as_ptr() as *const WCHAR,
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: (KFDF_ROAMABLE as ::core::ffi::c_int
                | KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_PUBLISHEXPANDEDPATH as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_DeviceMetadataStore,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_4E73FCBAACF2.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_ProgramData,
            path: RUSTCONV_C2R_WSTR_4B3A5B737EE2.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const GUID_NULL,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: 0 as KF_CATEGORY,
            name: ::core::ptr::null::<WCHAR>(),
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_DocumentsLibrary,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_ED33297FA10B.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Libraries,
            path: RUSTCONV_C2R_WSTR_3DEC42F95FB9.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_08296FAE6586.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: (KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_STREAM as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Downloads,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_871AD58AD136.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_871AD58AD136.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: (KFDF_ROAMABLE as ::core::ffi::c_int
                | KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_PUBLISHEXPANDEDPATH as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Games,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_1A89CDFC4B57.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_2AB617E62EC5.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_GameTasks,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_1D28749B1568.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_LocalAppData,
            path: RUSTCONV_C2R_WSTR_83FA33AA89C1.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: KFDF_LOCAL_REDIRECT_ONLY,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_HomeGroup,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_5EFDFBAF7F2F.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_C7ED65BC07B7.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ImplicitAppShortcuts,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_CD7EB1CDABC1.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_UserPinned,
            path: RUSTCONV_C2R_WSTR_CD7EB1CDABC1.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Libraries,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_8E16DBEE43B3.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_RoamingAppData,
            path: RUSTCONV_C2R_WSTR_98B419C79AB3.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: (KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_PUBLISHEXPANDEDPATH as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Links,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_75E20B0E822E.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_75E20B0E822E.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_D834667DFA81.as_ptr() as *const WCHAR,
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: (KFDF_ROAMABLE as ::core::ffi::c_int
                | KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_PUBLISHEXPANDEDPATH as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_LocalAppDataLow,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_F5DE38387901.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_22A29D219237.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_NOT_CONTENT_INDEXED as DWORD,
            flags: (KFDF_LOCAL_REDIRECT_ONLY as ::core::ffi::c_int
                | KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_PUBLISHEXPANDEDPATH as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_MusicLibrary,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_1A255237464E.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Libraries,
            path: RUSTCONV_C2R_WSTR_FF2F9A509574.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_2DAD3ED088D1.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: (KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_STREAM as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_OriginalImages,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_EECD4B29D6EA.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_LocalAppData,
            path: RUSTCONV_C2R_WSTR_77F0D2636DA7.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_PhotoAlbums,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_06754F18EF72.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Pictures,
            path: RUSTCONV_C2R_WSTR_49CB870A7EFA.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_PicturesLibrary,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_8AACF01162D7.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Libraries,
            path: RUSTCONV_C2R_WSTR_968084D89199.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_B3C6F1AAEA96.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: (KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_STREAM as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Playlists,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_5A52AE932343.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Music,
            path: RUSTCONV_C2R_WSTR_5A52AE932343.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ProgramFilesX64,
            // `#ifdef _WIN64` in the C: a 32-bit Windows has no x64 Program Files.
            r#type: if cfg!(target_pointer_width = "64") { CSIDL_Type_CurrVer } else { CSIDL_Type_NonExistent },
            value: if cfg!(target_pointer_width = "64") { RUSTCONV_C2R_WSTR_5926D68261C3.as_ptr() as *const WCHAR } else { ::core::ptr::null() },
            def_path: if cfg!(target_pointer_width = "64") { RUSTCONV_C2R_WSTR_F840BA8F661A.as_ptr() as *const WCHAR } else { ::core::ptr::null() },
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_06542F4F6109.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_ProgramFilesCommonX64,
            // `#ifdef _WIN64` in the C: a 32-bit Windows has no x64 Program Files.
            r#type: if cfg!(target_pointer_width = "64") { CSIDL_Type_CurrVer } else { CSIDL_Type_NonExistent },
            value: if cfg!(target_pointer_width = "64") { RUSTCONV_C2R_WSTR_F63230D44CAC.as_ptr() as *const WCHAR } else { ::core::ptr::null() },
            def_path: if cfg!(target_pointer_width = "64") { RUSTCONV_C2R_WSTR_CB8BDCA36845.as_ptr() as *const WCHAR } else { ::core::ptr::null() },
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_F63230D44CAC.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Public,
            r#type: CSIDL_Type_AllUsers,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_B02354C654AE.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_EC8817F375D6.as_ptr() as *const WCHAR,
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_PublicDownloads,
            r#type: CSIDL_Type_AllUsers,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_90DDC108F28B.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Public,
            path: RUSTCONV_C2R_WSTR_871AD58AD136.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_PublicGameTasks,
            r#type: CSIDL_Type_ProgramData,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_A97B99E6AD32.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_ProgramData,
            path: RUSTCONV_C2R_WSTR_83FA33AA89C1.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: KFDF_LOCAL_REDIRECT_ONLY,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_PublicLibraries,
            r#type: CSIDL_Type_AllUsers,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_C6FBCBD47627.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Public,
            path: RUSTCONV_C2R_WSTR_8E16DBEE43B3.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: (FILE_ATTRIBUTE_READONLY | FILE_ATTRIBUTE_HIDDEN) as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_PublicRingtones,
            r#type: CSIDL_Type_ProgramData,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_4DDEACBD32AB.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_ProgramData,
            path: RUSTCONV_C2R_WSTR_ED70032635FA.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_QuickLaunch,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_C79704442F74.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_RoamingAppData,
            path: RUSTCONV_C2R_WSTR_09B2BC9D4394.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_RecordedTVLibrary,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_BD1FA54911E5.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_PublicLibraries,
            path: RUSTCONV_C2R_WSTR_E687C618B0B3.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: (KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_STREAM as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Ringtones,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_198FE2048F6A.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_LocalAppData,
            path: RUSTCONV_C2R_WSTR_ED70032635FA.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SampleMusic,
            r#type: CSIDL_Type_AllUsers,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_DD43030B19E6.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_PublicMusic,
            path: RUSTCONV_C2R_WSTR_F5351FFE9E2D.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SamplePictures,
            r#type: CSIDL_Type_AllUsers,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_7565945B3949.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_PublicPictures,
            path: RUSTCONV_C2R_WSTR_5076D14EBD48.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SamplePlaylists,
            r#type: CSIDL_Type_AllUsers,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_2A40554B54B0.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_PublicMusic,
            path: RUSTCONV_C2R_WSTR_5EEAD82BDDBD.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SampleVideos,
            r#type: CSIDL_Type_AllUsers,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_A203258DF0FE.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_PublicVideos,
            path: RUSTCONV_C2R_WSTR_E08CD62482CF.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SavedGames,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_66834094F7C9.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_F000E772955D.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_F28549E63F1A.as_ptr() as *const WCHAR,
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: (KFDF_ROAMABLE as ::core::ffi::c_int
                | KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_PUBLISHEXPANDEDPATH as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SavedSearches,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_BB64AB42FEB6.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Profile,
            path: RUSTCONV_C2R_WSTR_BB64AB42FEB6.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_27F74D1A57CF.as_ptr() as *const WCHAR,
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: (KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_PUBLISHEXPANDEDPATH as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SEARCH_CSC,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_10AC2F4AA0CF.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_7B34CBF14453.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SEARCH_MAPI,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_36FC17897332.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_A18703224550.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SearchHome,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_E61AA1B7E3E6.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_C3A5277FA881.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SidebarDefaultParts,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_COMMON,
            name: RUSTCONV_C2R_WSTR_7EDA2133B73B.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_ProgramFiles,
            path: RUSTCONV_C2R_WSTR_778D293C8046.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SidebarParts,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_6B4DC30CB38A.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_LocalAppData,
            path: RUSTCONV_C2R_WSTR_197A50763AD4.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SyncManagerFolder,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_B632D5BF77F0.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_D481703558F9.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SyncResultsFolder,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_6E6144D673AF.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_078A83E58BED.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_SyncSetupFolder,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_281B1D303196.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_B214D41738DD.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_UserPinned,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_AE283F456730.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_QuickLaunch,
            path: RUSTCONV_C2R_WSTR_AE283F456730.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_HIDDEN as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_UserProfiles,
            r#type: CSIDL_Type_CurrVer,
            value: RUSTCONV_C2R_WSTR_8274397E0662.as_ptr() as *const WCHAR,
            def_path: RUSTCONV_C2R_WSTR_8274397E0662.as_ptr() as *const WCHAR,
            category: KF_CATEGORY_FIXED,
            name: RUSTCONV_C2R_WSTR_53424C4FA56C.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: KFDF_PRECREATE,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_UserProgramFiles,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_9533B4059E17.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_LocalAppData,
            path: RUSTCONV_C2R_WSTR_ECAE79F7CE7F.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_UserProgramFilesCommon,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_C2DD3C630792.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_UserProgramFiles,
            path: RUSTCONV_C2R_WSTR_7E503732A468.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_UsersFiles,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_7B81D1811955.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_56F88486FC15.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_UsersLibraries,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_VIRTUAL,
            name: RUSTCONV_C2R_WSTR_80CB8070C189.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: ::core::ptr::null::<WCHAR>(),
            parsing: RUSTCONV_C2R_WSTR_F7C8308ED73B.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_VideosLibrary,
            r#type: CSIDL_Type_Disallowed,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_5A7A088B7CC1.as_ptr() as *const WCHAR,
            parent: ::core::ptr::null::<KNOWNFOLDERID>(),
            path: RUSTCONV_C2R_WSTR_A49BA47846AB.as_ptr() as *const WCHAR,
            parsing: RUSTCONV_C2R_WSTR_8BA1B34CC968.as_ptr() as *const WCHAR,
            attributes: 0,
            flags: 0 as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_AccountPictures,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_36DEA544C986.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_RoamingAppData,
            path: RUSTCONV_C2R_WSTR_169A334C2AC2.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: FILE_ATTRIBUTE_READONLY as DWORD,
            flags: (KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_ROAMABLE as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_Screenshots,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_2B9FAB1CA91C.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_Pictures,
            path: RUSTCONV_C2R_WSTR_2B9FAB1CA91C.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: (KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_ROAMABLE as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
        CSIDL_DATA {
            id: &raw const FOLDERID_AppDataDocuments,
            r#type: CSIDL_Type_User,
            value: ::core::ptr::null::<WCHAR>(),
            def_path: ::core::ptr::null::<WCHAR>(),
            category: KF_CATEGORY_PERUSER,
            name: RUSTCONV_C2R_WSTR_C4D8B7420C89.as_ptr() as *const WCHAR,
            parent: &raw const FOLDERID_LocalAppData,
            path: RUSTCONV_C2R_WSTR_7DD350FE0D9B.as_ptr() as *const WCHAR,
            parsing: ::core::ptr::null::<WCHAR>(),
            attributes: 0,
            flags: (KFDF_PRECREATE as ::core::ffi::c_int
                | KFDF_ROAMABLE as ::core::ffi::c_int) as KF_DEFINITION_FLAGS,
            typeid: ::core::ptr::null::<FOLDERTYPEID>(),
            nShell32IconIndex: 0,
        },
    ];

// nolint: struct-vs-clang (Rust-only: wine/shellpath.c is not compiled; SHAlloc'd at size_of::<Self>() and read only by the Rust vtable methods, COM callers see only the iface pointer)
#[repr(C)]
pub struct IApplicationDestinationsImpl {
    pub IApplicationDestinations_iface: IApplicationDestinations,
    pub ref_: LONG,
}
pub type PIApplicationDestinationsImpl = *mut IApplicationDestinationsImpl;

// nolint: struct-vs-clang (Rust-only: wine/shellpath.c is not compiled; SHAlloc'd at size_of::<Self>() and read only by the Rust vtable methods, COM callers see only the iface pointer)
#[repr(C)]
pub struct IApplicationDocumentListsImpl {
    pub IApplicationDocumentLists_iface: IApplicationDocumentLists,
    pub ref_: LONG,
}
pub type PIApplicationDocumentListsImpl = *mut IApplicationDocumentListsImpl;

pub const CSIDL_CONTACTS: i32 = 0x0043;
pub const CSIDL_DOWNLOADS: i32 = 0x0047;
pub const CSIDL_LINKS: i32 = 0x004d;
pub const CSIDL_APPDATA_LOCALLOW: i32 = 0x004e;
pub const CSIDL_SAVED_GAMES: i32 = 0x0062;
pub const CSIDL_SEARCHES: i32 = 0x0063;

pub type CSIDL_Type = i32;
pub const CSIDL_Type_User: CSIDL_Type = 0;
pub const CSIDL_Type_AllUsers: CSIDL_Type = 1;
pub const CSIDL_Type_CurrVer: CSIDL_Type = 2;
pub const CSIDL_Type_Disallowed: CSIDL_Type = 3;
pub const CSIDL_Type_NonExistent: CSIDL_Type = 4;
pub const CSIDL_Type_WindowsPath: CSIDL_Type = 5;
pub const CSIDL_Type_SystemPath: CSIDL_Type = 6;
pub const CSIDL_Type_SystemX86Path: CSIDL_Type = 7;
pub const CSIDL_Type_ProgramData: CSIDL_Type = 8;

#[repr(C)]
pub struct CSIDL_DATA {
    pub id: *const KNOWNFOLDERID,
    pub r#type: CSIDL_Type,
    pub value: PCWSTR,
    pub def_path: PCWSTR,
    pub category: KF_CATEGORY,
    pub name: PCWSTR,
    pub parent: *const KNOWNFOLDERID,
    pub path: PCWSTR,
    pub parsing: PCWSTR,
    pub attributes: DWORD,
    pub flags: KF_DEFINITION_FLAGS,
    pub typeid: *const FOLDERTYPEID,
    pub nShell32IconIndex: INT,
}

pub const CSIDL_DATA_ZERO: CSIDL_DATA = unsafe { core::mem::zeroed() };

#[repr(C)]
pub struct knownfolder {
    pub IKnownFolder_iface: IKnownFolder,
    pub refs: LONG,
    pub id: KNOWNFOLDERID,
    pub registryPath: LPWSTR,
}

#[repr(C)]
pub struct foldermanager {
    pub IKnownFolderManager_iface: IKnownFolderManager,
    pub refs: LONG,
    pub num_ids: UINT,
    pub ids: *mut KNOWNFOLDERID,
}
#[no_mangle]
pub unsafe extern "system" fn IsRemovableDrive(iDrive: DWORD) -> BOOL {
    let mut szRoot: [WCHAR; 4] = CPP_COM_WSTR_68F359084C92;
    assert!((0x0041 as DWORD).wrapping_add(iDrive) <= 0x005A);
    szRoot[0 as usize] = (0x0041 as DWORD).wrapping_add(iDrive) as WCHAR;
    (GetDriveTypeW(szRoot.as_ptr()) == DRIVE_REMOVABLE) as BOOL
}
unsafe extern "system" fn PathSearchOnExtensionsW(
    pszPath: LPWSTR,
    ppszDirs: *mut LPCWSTR,
    bDoSearch: BOOL,
    dwWhich: DWORD,
) -> BOOL {
    if *PathFindExtensionW(pszPath) != 0 {
        return FALSE;
    }

    if bDoSearch != 0 {
        return PathFindOnPathExW(pszPath, ppszDirs, dwWhich);
    } else {
        return PathFileExistsDefExtW(pszPath, dwWhich);
    }
}
unsafe extern "system" fn PathIsAbsoluteW(path: LPCWSTR) -> BOOL {
    return (PathIsUNCW(path) != 0 || (PathGetDriveNumberW(path) != -1 && *path.add(2) == 0x005Cu16)) as BOOL;
}

unsafe extern "system" fn PathMakeAbsoluteW(path: LPWSTR) -> BOOL {
    let mut path1: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut cch: DWORD = 0;
    if path.is_null() {
        return FALSE;
    }
    cch = GetCurrentDirectoryW(_countof!(path1) as DWORD, path1.as_mut_ptr());
    if cch == 0 || cch as usize > _countof!(path1) as usize {
        return FALSE;
    }
    (PathCombineW(path, path1.as_mut_ptr(), path) != core::ptr::null_mut()) as BOOL
}
unsafe extern "system" fn PathQualifyExW(pszPath: LPWSTR, pszDir: LPCWSTR, dwFlags: DWORD) {
    let mut iDrive: INT = 0;
    let mut cchPathLeft: INT = 0;
    let mut szTemp: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut szRoot: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut pchTemp: PWCHAR = szTemp.as_mut_ptr();
    let mut pchPath: PWCHAR = core::ptr::null_mut();
    let mut bLFN: BOOL = 0;

    if (StringCchCopyW(szTemp.as_mut_ptr(), (_countof!(szTemp)) as _, pszPath)) < 0 {
        return;
    }

    FixSlashesAndColonW(szTemp.as_mut_ptr());

    cchPathLeft = (MAX_PATH) as INT;

    if PathIsUNCW(szTemp.as_mut_ptr()) == 0 {
        iDrive = PathGetDriveNumberW(szTemp.as_mut_ptr()) as INT;
        if iDrive == -(1) {
            if pszDir.is_null()
                || (StringCchCopyW(szRoot.as_mut_ptr(), (_countof!(szRoot)) as _, pszDir)) < 0
            {
                szRoot[0 as usize] = UNICODE_NULL;
                GetWindowsDirectoryW(szRoot.as_mut_ptr(), _countof!(szRoot));
                iDrive = PathGetDriveNumberW(szRoot.as_mut_ptr()) as INT;
                if iDrive != -(1) {
                    PathBuildRootW(szRoot.as_mut_ptr(), iDrive);
                }
            }

            if szTemp[0 as usize] == 0x005Cu16 {
                PathStripToRootW(szRoot.as_mut_ptr());
            }
        } else {
            PathBuildRootW(szRoot.as_mut_ptr(), iDrive);
            pchTemp = pchTemp.offset(2 as isize);
            if *pchTemp == 0x005Cu16 {
                pchTemp = pchTemp.offset(1);
            }
        }

        bLFN = IsLFNDriveW(szRoot.as_mut_ptr());
        if bLFN == 0 {
            let mut pch: PWCHAR = core::ptr::null_mut();
            pch = pchTemp;
            while *pch != UNICODE_NULL {
                if PathIsValidCharW(*pch, VALID_SHORT_PATH_CHAR_CLASSES) == 0 {
                    *pch = 0x005Fu16;
                }
                pch = pch.offset(1);
            }
        }

        StringCchCopyW(pszPath, (MAX_PATH) as _, szRoot.as_mut_ptr());
        cchPathLeft -= lstrlenW(pszPath) + 1;
    } else {
        bLFN = IsLFNDriveW(pchTemp);
        if bLFN != 0 {
            *pszPath.offset(2 as isize) = UNICODE_NULL;
            cchPathLeft -= 2 + 1;
            pchTemp = pchTemp.offset(2 as isize);
        } else {
            let mut pchSlash: PWCHAR =
                StrChrW(pszPath.offset(2 as isize), 0x005Cu16) as PWCHAR;
            if !pchSlash.is_null() {
                pchSlash =
                    StrChrW(pchSlash.offset(1 as isize), 0x005Cu16) as PWCHAR;
            }

            if !pchSlash.is_null() {
                *pchSlash.offset(1 as isize) = UNICODE_NULL;
                pchTemp = pchTemp.offset(pchSlash.offset_from(pszPath) as isize);
                cchPathLeft -= (pchSlash.offset_from(pszPath) as SIZE_T) as INT + 1;
            } else {
                bLFN = TRUE;
                *pszPath.offset(2 as isize) = UNICODE_NULL;
                cchPathLeft -= 2;
                pchTemp = pchTemp.offset(2 as isize);
            }
        }
    }

    while *pchTemp != 0 && cchPathLeft > 0 {
        if *pchTemp == 0x002Eu16 {
            let mut bDots: BOOL = FALSE;

            if *pchTemp.offset(1 as isize) == UNICODE_NULL
                || *pchTemp.offset(1 as isize) == 0x005Cu16
            {
                bDots = TRUE;
            } else if *pchTemp.offset(1 as isize) == 0x002Eu16
                && (*pchTemp.offset(2 as isize) == UNICODE_NULL
                    || *pchTemp.offset(2 as isize) == 0x005Cu16)
            {
                PathRemoveFileSpecW(pszPath);
                bDots = TRUE;
            }

            if bDots != 0 {
                while *pchTemp != 0 && *pchTemp != 0x005Cu16 {
                    pchTemp = pchTemp.offset(1);
                }
                while *pchTemp == 0x005Cu16 {
                    pchTemp = pchTemp.offset(1);
                }
                continue;
            }
        }

        if PathAddBackslashW(pszPath).is_null() {
            break;
        }

        cchPathLeft -= 1;

        pchPath = pszPath.offset(lstrlenW(pszPath) as isize);

        if bLFN == 0 {
            let mut pchDot: PWCHAR = core::ptr::null_mut();
            let mut ich: INT = 0;
            let mut szTitle: [WCHAR; 8 + 1] = [0; 8 + 1];
            let mut cchTitle: INT = 0;
            let mut szDotExtension: [WCHAR; 1 + 3 + 1] = [0; 1 + 3 + 1];
            let mut cchDotExtension: INT = 0;

            while *pchTemp != 0 && *pchTemp != 0x005Cu16 {
                if *pchTemp == 0x002Eu16 {
                    pchDot = pchTemp;
                    cchDotExtension = 0;
                    ZeroMemory(
                        szDotExtension.as_mut_ptr() as *mut _,
                        core::mem::size_of_val(&szDotExtension),
                    );
                }

                if !pchDot.is_null() {
                    if cchDotExtension < 1 + 3 {
                        szDotExtension[cchDotExtension as usize] = *pchTemp;
                        cchDotExtension += 1;
                    }
                } else if cchTitle < 8 {
                    szTitle[cchTitle as usize] = *pchTemp;
                    cchTitle += 1;
                }

                pchTemp = pchTemp.offset(1);
            }

            while szTitle[ich as usize] != 0 && cchPathLeft > 0 {
                *pchPath = szTitle[ich as usize];
                pchPath = pchPath.offset(1);
                cchPathLeft -= 1;
                ich += 1;
            }

            if !pchDot.is_null() {
                ich = 0;
                while szDotExtension[ich as usize] != 0 && cchPathLeft > 0 {
                    *pchPath = szDotExtension[ich as usize];
                    pchPath = pchPath.offset(1);
                    cchPathLeft -= 1;
                    ich += 1;
                }
            }
        } else {
            while *pchTemp != UNICODE_NULL && *pchTemp != 0x005Cu16 && cchPathLeft > 0 {
                *pchPath = *pchTemp;
                pchPath = pchPath.offset(1);
                pchTemp = pchTemp.offset(1);
                cchPathLeft -= 1;
            }
        }

        while *pchTemp == 0x005Cu16 {
            pchTemp = pchTemp.offset(1);
        }

        *pchPath = UNICODE_NULL;
    }

    PathRemoveBackslashW(pszPath);

    if (dwFlags & 1) == 0 {
        pchPath = CharPrevW(
            pszPath,
            pszPath.offset(lstrlenW(pszPath) as isize),
        ) as PWCHAR;
        if *pchPath == 0x002Eu16 {
            *pchPath = UNICODE_NULL;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn SHELL_GetUserProfileDirectoryW(mut hToken: HANDLE, mut szPath: LPWSTR, mut lpcchPath: LPDWORD) -> BOOL {
    let mut result: BOOL;
    if hToken.is_null() {
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY as DWORD, core::ptr::addr_of_mut!(hToken));
        result = GetUserProfileDirectoryW(hToken, szPath, lpcchPath);
        CloseHandle(hToken);
    } else if (hToken as isize as INT) == -1 {
        result = GetDefaultUserProfileDirectoryW(szPath, lpcchPath);
    } else {
        result = GetUserProfileDirectoryW(hToken, szPath, lpcchPath);
    }
    result
}
#[no_mangle]
pub unsafe extern "system" fn PathAppendAW(lpszPath1: LPVOID, lpszPath2: LPCVOID) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathAppendW(lpszPath1 as PWSTR, lpszPath2 as PCWSTR);
    }
    return PathAppendA(lpszPath1 as PSTR, lpszPath2 as PCSTR);
}
#[no_mangle]
pub unsafe extern "system" fn PathCombineAW(
    mut szDest: LPVOID,
    mut lpszDir: LPCVOID,
    mut lpszFile: LPCVOID,
) -> LPVOID {
    if SHELL_OsIsUnicode() != 0 {
        return PathCombineW(szDest as LPWSTR, lpszDir as LPCWSTR, lpszFile as LPCWSTR) as LPVOID;
    }
    return PathCombineA(szDest as LPSTR, lpszDir as LPCSTR, lpszFile as LPCSTR) as LPVOID;
}
#[no_mangle]
pub unsafe extern "system" fn PathAddBackslashAW(lpszPath: LPVOID) -> LPVOID {
    if SHELL_OsIsUnicode() != 0 {
        return PathAddBackslashW(lpszPath as PWSTR) as LPVOID;
    }
    return PathAddBackslashA(lpszPath as PSTR) as LPVOID;
}
#[no_mangle]
pub unsafe extern "system" fn PathBuildRootAW(lpszPath: LPVOID, drive: core::ffi::c_int) -> LPVOID {
    if SHELL_OsIsUnicode() != 0 {
        return PathBuildRootW(lpszPath as LPWSTR, drive) as LPVOID;
    }
    PathBuildRootA(lpszPath as LPSTR, drive) as LPVOID
}

#[no_mangle]
pub unsafe extern "system" fn PathFindFileNameAW(lpszPath: LPCVOID) -> LPVOID {
    if SHELL_OsIsUnicode() != 0 {
        return PathFindFileNameW(lpszPath as LPCWSTR) as LPVOID;
    }
    return PathFindFileNameA(lpszPath as LPCSTR) as LPVOID;
}

#[no_mangle]
pub unsafe extern "system" fn PathFindExtensionAW(lpszPath: LPCVOID) -> LPVOID {
    if SHELL_OsIsUnicode() != 0 {
        return PathFindExtensionW(lpszPath as LPCWSTR) as LPVOID;
    }
    PathFindExtensionA(lpszPath as LPCSTR) as LPVOID
}
unsafe extern "C" fn PathGetExtensionA(mut lpszPath: LPCSTR) -> LPSTR {
    lpszPath = PathFindExtensionA(lpszPath) as LPCSTR;
    (if *lpszPath != 0 {
        lpszPath.offset(1 as isize)
    } else {
        lpszPath
    }) as LPSTR
}
unsafe extern "C" fn PathGetExtensionW(mut lpszPath: LPCWSTR) -> LPWSTR {
    lpszPath = PathFindExtensionW(lpszPath) as LPCWSTR;
    (if *lpszPath != 0 {
        lpszPath.add(1)
    } else {
        lpszPath
    }) as LPWSTR
}
#[no_mangle]
pub unsafe extern "system" fn PathGetExtensionAW(lpszPath: LPCVOID, void1: DWORD, void2: DWORD) -> LPVOID {
    if SHELL_OsIsUnicode() != 0 {
        return PathGetExtensionW(lpszPath as LPCWSTR) as LPVOID;
    }
    return PathGetExtensionA(lpszPath as LPCSTR) as LPVOID;
}
/// shell32.spec `158 stdcall -noname PathGetExtension(wstr long long) SHPathGetExtensionW`:
/// the spec still binds ordinal 158 to this name; the C's body is PathGetExtensionAW above.
#[no_mangle]
pub unsafe extern "system" fn SHPathGetExtensionW(lpszPath: LPCVOID, void1: DWORD, void2: DWORD) -> LPVOID {
    PathGetExtensionAW(lpszPath, void1, void2)
}

#[no_mangle]
pub unsafe extern "system" fn PathGetArgsAW(lpszPath: LPVOID) -> LPVOID {
    if SHELL_OsIsUnicode() != 0 {
        return PathGetArgsW(lpszPath as LPCWSTR) as LPVOID;
    }
    return PathGetArgsA(lpszPath as LPCSTR) as LPVOID;
}

#[no_mangle]
pub unsafe extern "system" fn PathGetDriveNumberAW(lpszPath: LPVOID) -> core::ffi::c_int {
    if SHELL_OsIsUnicode() != 0 {
        return PathGetDriveNumberW(lpszPath as LPCWSTR);
    }
    PathGetDriveNumberA(lpszPath as LPCSTR)
}

#[no_mangle]
pub unsafe extern "system" fn PathRemoveFileSpecAW(lpszPath: LPVOID) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathRemoveFileSpecW(lpszPath as LPWSTR);
    }
    return PathRemoveFileSpecA(lpszPath as LPSTR);
}
#[no_mangle]
pub unsafe extern "system" fn PathStripPathAW(lpszPath: LPVOID) {
    if SHELL_OsIsUnicode() != 0 {
        PathStripPathW(lpszPath as LPWSTR);
    } else {
        PathStripPathA(lpszPath as LPSTR);
    }
}

#[no_mangle]
pub unsafe extern "system" fn PathStripToRootAW(lpszPath: LPVOID) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathStripToRootW(lpszPath as LPWSTR);
    }
    PathStripToRootA(lpszPath as LPSTR)
}

#[no_mangle]
pub unsafe extern "system" fn PathRemoveArgsAW(lpszPath: LPVOID) {
    if SHELL_OsIsUnicode() != 0 {
        PathRemoveArgsW(lpszPath as LPWSTR);
    } else {
        PathRemoveArgsA(lpszPath as LPSTR);
    }
}

#[no_mangle]
pub unsafe extern "system" fn PathRemoveExtensionAW(lpszPath: LPVOID) {
    if SHELL_OsIsUnicode() != 0 {
        PathRemoveExtensionW(lpszPath as LPWSTR);
    } else {
        PathRemoveExtensionA(lpszPath as LPSTR);
    }
}
unsafe extern "C" fn PathGetShortPathA(pszPath: LPSTR) {
    let mut path: [CHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    if GetShortPathNameA(pszPath as LPCSTR, path.as_mut_ptr(), MAX_PATH as DWORD) != 0 {
        lstrcpyA(pszPath, path.as_ptr() as LPCSTR);
    }
}
unsafe extern "C" fn PathGetShortPathW(pszPath: LPWSTR) {
    let mut path: [WCHAR; (MAX_PATH) as _] = [0 as WCHAR; (MAX_PATH) as _];

    if GetShortPathNameW(pszPath as LPCWSTR, path.as_mut_ptr(), MAX_PATH) != 0
    {
        lstrcpyW(pszPath, path.as_ptr());
    }
}
#[no_mangle]
pub unsafe extern "system" fn PathGetShortPathAW(pszPath: LPVOID) {
    if SHELL_OsIsUnicode() != 0 {
        PathGetShortPathW(pszPath as LPWSTR);
    }
    PathGetShortPathA(pszPath as LPSTR);
}
#[no_mangle]
pub unsafe extern "system" fn PathRemoveBlanksAW(str: LPVOID) {
    if SHELL_OsIsUnicode() != 0 {
        PathRemoveBlanksW(str as LPWSTR);
    } else {
        PathRemoveBlanksA(str as LPSTR);
    }
}
#[no_mangle]
pub unsafe extern "system" fn PathQuoteSpacesAW(lpszPath: LPVOID) {
    if SHELL_OsIsUnicode() != 0 {
        PathQuoteSpacesW(lpszPath as LPWSTR);
    } else {
        PathQuoteSpacesA(lpszPath as LPSTR);
    }
}
#[no_mangle]
pub unsafe extern "system" fn PathUnquoteSpacesAW(str: LPVOID) {
    if SHELL_OsIsUnicode() != 0 {
        PathUnquoteSpacesW(str as LPWSTR);
    } else {
        PathUnquoteSpacesA(str as LPSTR);
    }
}

#[no_mangle]
pub unsafe extern "system" fn PathParseIconLocationAW(lpszPath: LPVOID) -> ::core::ffi::c_int {
    if SHELL_OsIsUnicode() != 0 {
        return PathParseIconLocationW(lpszPath as LPWSTR);
    }
    return PathParseIconLocationA(lpszPath as LPSTR);
}

#[no_mangle]
pub unsafe extern "system" fn PathIsUNCAW(lpszPath: LPCVOID) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathIsUNCW(lpszPath as LPCWSTR);
    }
    PathIsUNCA(lpszPath as LPCSTR)
}

#[no_mangle]
pub unsafe extern "system" fn PathIsRelativeAW(lpszPath: LPCVOID) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathIsRelativeW(lpszPath as LPCWSTR);
    }
    PathIsRelativeA(lpszPath as LPCSTR)
}

#[no_mangle]
pub unsafe extern "system" fn PathIsRootAW(lpszPath: LPCVOID) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathIsRootW(lpszPath as LPCWSTR);
    }
    PathIsRootA(lpszPath as LPCSTR)
}
unsafe extern "C" fn PathIsExeA(lpszPath: LPCSTR) -> BOOL {
    let lpszExtension: LPCSTR = PathGetExtensionA(lpszPath);
    let mut i: i32;
    let lpszExtensions: [LPCSTR; 8] = [
        b"exe\0".as_ptr() as LPCSTR,
        b"com\0".as_ptr() as LPCSTR,
        b"pif\0".as_ptr() as LPCSTR,
        b"cmd\0".as_ptr() as LPCSTR,
        b"bat\0".as_ptr() as LPCSTR,
        b"scf\0".as_ptr() as LPCSTR,
        b"scr\0".as_ptr() as LPCSTR,
        core::ptr::null(),
    ];

    i = 0;
    while !lpszExtensions[i as usize].is_null() {
        if lstrcmpiA(lpszExtension, lpszExtensions[i as usize]) == 0 {
            return TRUE;
        }
        i += 1;
    }

    return FALSE;
}
#[no_mangle]
pub unsafe extern "C" fn PathIsExeW(lpszPath: LPCWSTR) -> BOOL {
    let lpszExtension: LPCWSTR = PathGetExtensionW(lpszPath) as LPCWSTR;
    let mut i: core::ffi::c_int;
    static lpszExtensions: [[WCHAR; 4]; 8] = [
        CPP_COM_WSTR_D5B988E0271D,
        CPP_COM_WSTR_513F64517CF6,
        CPP_COM_WSTR_04D010F54E3B,
        CPP_COM_WSTR_9E75AAFB528D,
        CPP_COM_WSTR_FA5006293513,
        CPP_COM_WSTR_ED0198A1E2B6,
        CPP_COM_WSTR_F1C8EC2A259C,
        [0; 4],
    ];

    i = 0 as core::ffi::c_int;
    while lpszExtensions[i as usize][0 as usize] != 0 {
        if wcsicmp(lpszExtension, lpszExtensions[i as usize].as_ptr()) == 0 {
            return TRUE;
        }
        i += 1;
    }

    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn PathIsExeAW(path: LPCVOID) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathIsExeW(path as LPCWSTR);
    }
    return PathIsExeA(path as LPCSTR);
}

#[no_mangle]
pub unsafe extern "system" fn PathIsDirectoryAW(lpszPath: LPCVOID) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathIsDirectoryW(lpszPath as LPCWSTR);
    }
    return PathIsDirectoryA(lpszPath as LPCSTR);
}

#[no_mangle]
pub unsafe extern "system" fn PathFileExistsAW(lpszPath: LPCVOID) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathFileExistsW(lpszPath as PCWSTR);
    }
    return PathFileExistsA(lpszPath as *const i8);
}

#[no_mangle]
pub unsafe extern "system" fn PathMatchSpecAW(name: LPVOID, mask: LPVOID) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathMatchSpecW(name as LPCWSTR, mask as LPCWSTR);
    }
    PathMatchSpecA(name as LPCSTR, mask as LPCSTR)
}
#[no_mangle]
pub unsafe extern "system" fn PathIsSameRootAW(lpszPath1: LPCVOID, lpszPath2: LPCVOID) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathIsSameRootW(lpszPath1 as LPCWSTR, lpszPath2 as LPCWSTR);
    }
    PathIsSameRootA(lpszPath1 as LPCSTR, lpszPath2 as LPCSTR)
}

#[no_mangle]
pub unsafe extern "system" fn IsLFNDriveA(lpszPath: LPCSTR) -> BOOL {
    let mut szBuffW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut pszW: *mut WCHAR = core::ptr::null_mut();
    if !lpszPath.is_null() {
        SHAnsiToUnicode(lpszPath, szBuffW.as_mut_ptr() as LPWSTR, _countof!(szBuffW) as INT);
        pszW = szBuffW.as_mut_ptr();
    }
    IsLFNDriveW(pszW as LPCWSTR)
}

#[no_mangle]
pub unsafe extern "system" fn IsLFNDriveW(mut lpszPath: LPCWSTR) -> BOOL {
    let mut cchMaxFileName: DWORD = 0;
    let mut iDrive: DWORD = 0;
    let mut szRoot: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    if lpszPath.is_null() || *lpszPath.offset(0 as isize) == UNICODE_NULL {
        szRoot[0 as usize] = 0;
        GetWindowsDirectoryW(szRoot.as_mut_ptr(), _countof!(szRoot) as DWORD);
        lpszPath = szRoot.as_ptr();
    }

    if PathIsUNCW(lpszPath) != 0 {
        StringCchCopyW(szRoot.as_mut_ptr(), (_countof!(szRoot) as DWORD) as _, lpszPath);
        PathStripToRootW(szRoot.as_mut_ptr());

        if StrChrW(szRoot.as_ptr().offset(2 as isize), 0x005Cu16).is_null() {
            return TRUE;
        }

        StringCchCatW(szRoot.as_mut_ptr(), (_countof!(szRoot) as DWORD) as _, CPP_COM_WSTR_B7FC02907B1F.as_ptr());
    } else {
        iDrive = (((*lpszPath.offset(0 as isize) as i32) - 0x0041i32)
            & 0x1F) as DWORD;
        PathBuildRootW(szRoot.as_mut_ptr(), (iDrive) as i32);

        if IsRemovableDrive(iDrive) == 0 {
        }
    }

    if GetVolumeInformationW(
        szRoot.as_ptr(),
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        &mut cchMaxFileName,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0,
    ) == 0
    {
        return TRUE;
    }

    (cchMaxFileName > MSDOS_8DOT3_LEN) as BOOL
}
#[no_mangle]
pub unsafe extern "system" fn IsLFNDriveAW(lpszPath: LPCVOID) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return IsLFNDriveW(lpszPath as LPCWSTR);
    }
    return IsLFNDriveA(lpszPath as LPCSTR);
}

unsafe extern "C" fn PathMakeUniqueNameA(
    lpszBuffer: LPSTR,
    dwBuffSize: DWORD,
    lpszShortName: LPCSTR,
    lpszLongName: LPCSTR,
    lpszPathName: LPCSTR,
) -> BOOL {
    // FIXME("%p %lu %s %s %s stub\n", lpszBuffer, dwBuffSize, debugstr_a(lpszShortName), debugstr_a(lpszLongName), debugstr_a(lpszPathName));
    TRUE
}
unsafe extern "C" fn PathMakeUniqueNameW(
    mut pszUniqueName: PWSTR,
    mut cchMax: UINT,
    mut pszTemplate: PCWSTR,
    mut pszLongPlate: PCWSTR,
    mut pszDir: PCWSTR,
) -> BOOL {
    if cchMax == 0 || pszUniqueName.is_null() {
        return FALSE;
    }

    *pszUniqueName.offset(0 as isize) = UNICODE_NULL;

    let mut pszDest: PWSTR = pszUniqueName;
    let mut dirLength: UINT = 0;
    if !pszDir.is_null() {
        if StringCchCopyW(
            pszUniqueName,
            (cchMax.wrapping_sub(1)) as _,
            pszDir,
        ) != S_OK
        {
            return FALSE;
        }

        pszDest = PathAddBackslashW(pszUniqueName) as PWSTR;
        if pszDest.is_null() {
            return FALSE;
        }

        dirLength = lstrlenW(pszDir) as UINT;
    }

    let mut pszTitle: PCWSTR = if !pszLongPlate.is_null() {
        pszLongPlate
    } else {
        pszTemplate
    };
    let mut pchDotExt: PCWSTR = core::ptr::null();
    let mut formatString: PCWSTR = CPP_COM_WSTR_A9EDBA2FC474.as_ptr();
    let mut maxCount: INT = 0;
    let mut cchTitle: INT = 0;

    // Before Vista any folder meant a short name; since then only a drive without long names does.
    if pszTitle.is_null() || IsLFNDriveW(pszDir) == 0 {
        if pszTemplate.is_null() {
            return FALSE;
        }

        pchDotExt = PathFindExtensionW(pszTemplate) as PCWSTR;

        cchTitle = pchDotExt.offset_from(pszTemplate) as INT;
        if cchTitle > 1 {
            let mut pch: PCWSTR = pchDotExt.offset(-(1));
            while cchTitle > 1 && (0x0030u16 <= *pch && *pch <= 0x0039u16) {
                cchTitle -= 1;
                pch = pch.offset(-1);
            }
        }

        if cchTitle > MSDOS_8DOT3_FILENAME_TITLE_LEN - 1 {
            cchTitle = MSDOS_8DOT3_FILENAME_TITLE_LEN - 1;
        }

        let mut extLength: INT = lstrlenW(pchDotExt) as INT;
        while cchTitle > 1
            && (dirLength
                .wrapping_add(cchTitle as UINT)
                .wrapping_add(extLength as UINT)
                .wrapping_add(1)
                > cchMax.wrapping_sub(1))
        {
            cchTitle -= 1;
        }

        if cchTitle <= 0 {
            maxCount = 1;
        } else if cchTitle == 1 {
            maxCount = 10;
        } else {
            maxCount = 100;
        }

        pszTitle = pszTemplate;
    } else {
        let mut openParen: PCWSTR = StrChrW(pszTitle, 0x0028u16) as PCWSTR;
        if !openParen.is_null() {
            while !openParen.is_null() {
                let mut pch: PCWSTR = openParen.offset(1 as isize);
                while *pch >= 0x0030u16 && *pch <= 0x0039u16 {
                    pch = pch.offset(1);
                }

                if *pch == 0x0029u16 {
                    break;
                }

                openParen = StrChrW(openParen.offset(1 as isize), 0x0028u16) as PCWSTR;
            }

            if !openParen.is_null() {
                pchDotExt = openParen.offset(1 as isize);
                cchTitle = pchDotExt.offset_from(pszTitle) as INT;
            } else {
                pchDotExt = PathFindExtensionW(pszTitle) as PCWSTR;
                cchTitle = pchDotExt.offset_from(pszTitle) as INT;
                formatString = CPP_COM_WSTR_926483D22C70.as_ptr();
            }
        } else {
            pchDotExt = PathFindExtensionW(pszTitle) as PCWSTR;
            cchTitle = pchDotExt.offset_from(pszTitle) as INT;
            formatString = CPP_COM_WSTR_926483D22C70.as_ptr();
        }

        let mut remainingChars: INT = (cchMax as INT).wrapping_sub(
            (dirLength as INT)
                .wrapping_add(cchTitle)
                .wrapping_add(lstrlenW(formatString) - 2),
        );
        if remainingChars <= 0 {
            maxCount = 1;
        } else if remainingChars == 1 {
            maxCount = 10;
        } else if remainingChars == 2 {
            maxCount = 100;
        } else {
            maxCount = 1000;
        }
    }

    if StringCchCopyNW(
        pszDest,
        (cchMax.wrapping_sub(dirLength)) as _,
        pszTitle,
        cchTitle as size_t,
    ) != S_OK
    {
        return FALSE;
    }

    let mut pchTitle: PWSTR = pszDest.offset(cchTitle as isize);
    let mut count: INT = 1;
    while count < maxCount {
        let mut tempName: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        if strsafe_rust::StringCchPrintfW!(
            tempName.as_mut_ptr(),
            _countof!(tempName),
            formatString,
            count,
        ) != S_OK
            || StringCchCatW(
                tempName.as_mut_ptr(),
                (_countof!(tempName)) as _,
                pchDotExt,
            ) != S_OK
        {
            return FALSE;
        }

        if StringCchCopyW(
            pchTitle,
            (cchMax as isize - pchTitle.offset_from(pszUniqueName)) as size_t,
            tempName.as_ptr(),
        ) != S_OK
        {
            return FALSE;
        }

        if PathFileExistsW(pszUniqueName) == 0 {
            return TRUE;
        }

        count += 1;
    }

    *pszUniqueName.offset(0 as isize) = UNICODE_NULL;
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn PathMakeUniqueNameAW(
    lpszBuffer: LPVOID,
    dwBuffSize: DWORD,
    lpszShortName: LPCVOID,
    lpszLongName: LPCVOID,
    lpszPathName: LPCVOID,
) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathMakeUniqueNameW(
            lpszBuffer as PWSTR,
            dwBuffSize as UINT,
            lpszShortName as PCWSTR,
            lpszLongName as PCWSTR,
            lpszPathName as PCWSTR,
        );
    }
    return PathMakeUniqueNameA(
        lpszBuffer as LPSTR,
        dwBuffSize,
        lpszShortName as LPCSTR,
        lpszLongName as LPCSTR,
        lpszPathName as LPCSTR,
    );
}

#[no_mangle]
pub unsafe extern "system" fn PathYetAnotherMakeUniqueName(buffer: LPWSTR, path: LPCWSTR, shortname: LPCWSTR, longname: LPCWSTR) -> BOOL {
    let mut pathW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut retW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut file: LPCWSTR;
    let mut ext: LPCWSTR;
    let mut i: core::ffi::c_int = 2;

    file = if !longname.is_null() { longname } else { shortname };
    PathCombineW(pathW.as_mut_ptr(), path, file);
    lstrcpyW(retW.as_mut_ptr(), pathW.as_ptr());
    PathRemoveExtensionW(pathW.as_mut_ptr());

    ext = PathFindExtensionW(file);

    while PathFileExistsW(retW.as_ptr()) != 0 {
        // A C TU: the count-form swprintf is wchar.h's inline over _vsnwprintf.
        _snwprintf(retW.as_mut_ptr(), retW.len(), CPP_COM_WSTR_541F25A6852B.as_ptr(), pathW.as_mut_ptr(), i, ext);
        i += 1;
    }

    lstrcpyW(buffer, retW.as_ptr());

    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn PathFindOnPathAW(sFile: LPVOID, sOtherDirs: *const LPCVOID) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathFindOnPathW((sFile).cast(), sOtherDirs as *mut LPCWSTR);
    }
    PathFindOnPathA((sFile).cast(), sOtherDirs as *mut LPCSTR)
}

#[no_mangle]
pub unsafe extern "system" fn PathCleanupSpec(lpszPathW: LPCWSTR, lpszFileW: LPWSTR) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut rc: DWORD = 0;
    let mut length: ::core::ffi::c_int = 0;

    if SHELL_OsIsUnicode() != 0 {
        let mut p: LPWSTR = lpszFileW;

        if !lpszPathW.is_null() {
            length = lstrlenW(lpszPathW) as ::core::ffi::c_int;
        }

        while *p != 0 {
            let gct: ::core::ffi::c_int = PathGetCharTypeW(*p) as ::core::ffi::c_int;
            if gct == (GCT_INVALID as i32) || gct == (GCT_WILD as i32) || gct == (GCT_SEPARATOR as i32) {
                *lpszFileW.offset(i as isize) = '-' as WCHAR;
                rc |= PCS_REPLACEDCHAR as DWORD;
            } else {
                *lpszFileW.offset(i as isize) = *p;
            }
            i += 1;
            p = p.offset(1);
            if length + i == (MAX_PATH as _) {
                rc |= (PCS_FATAL | PCS_PATHTOOLONG) as DWORD;
                break;
            }
        }
        *lpszFileW.offset(i as isize) = 0 as WCHAR;
    } else {
        let lpszFileA: LPSTR = lpszFileW as LPSTR;
        let lpszPathA: LPCSTR = lpszPathW as LPCSTR;
        let mut p: LPSTR = lpszFileA;

        if !lpszPathA.is_null() {
            length = strlen(lpszPathA) as ::core::ffi::c_int;
        }

        while *p != 0 {
            let gct: ::core::ffi::c_int = PathGetCharTypeA(*p as UCHAR) as ::core::ffi::c_int;
            if gct == (GCT_INVALID as i32) || gct == (GCT_WILD as i32) || gct == (GCT_SEPARATOR as i32) {
                *lpszFileA.offset(i as isize) = b'-' as CHAR;
                rc |= PCS_REPLACEDCHAR as DWORD;
            } else {
                *lpszFileA.offset(i as isize) = *p;
            }
            i += 1;
            p = p.offset(1);
            if length + i == (MAX_PATH as _) {
                rc |= (PCS_FATAL | PCS_PATHTOOLONG) as DWORD;
                break;
            }
        }
        *lpszFileA.offset(i as isize) = 0 as CHAR;
    }
    rc as ::core::ffi::c_int
}

#[no_mangle]
pub unsafe extern "system" fn PathQualifyA(pszPath: LPSTR) {
    let mut szPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    SHAnsiToUnicode(pszPath as LPCSTR, szPath.as_mut_ptr() as LPWSTR, _countof!(szPath) as INT);
    PathQualifyW(szPath.as_mut_ptr() as LPWSTR);
    SHUnicodeToAnsi(szPath.as_ptr() as LPCWSTR, pszPath, (MAX_PATH) as INT);
}
#[no_mangle]
pub unsafe extern "system" fn PathQualifyW(pszPath: LPWSTR) {
    PathQualifyExW(pszPath, core::ptr::null(), 0);
}
#[no_mangle]
pub unsafe extern "system" fn PathQualifyAW(pszPath: LPVOID) {
    if SHELL_OsIsUnicode() != 0 {
        PathQualifyW(pszPath as LPWSTR);
    } else {
        PathQualifyA(pszPath as LPSTR);
    }
}

#[no_mangle]
pub unsafe extern "system" fn PathResolveA(path: LPSTR, dirs: *mut LPCSTR, flags: DWORD) -> BOOL {
    let mut ret: BOOL = FALSE;
    let mut dirsW: *mut LPWSTR = core::ptr::null_mut();
    let mut iDir: DWORD = 0;
    let mut cDirs: DWORD = 0;
    let mut cbDirs: DWORD = 0;
    let mut pathW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    'cleanup: {
        if !dirs.is_null() {
            cDirs = 0;
            while !(*dirs.add(cDirs as usize)).is_null() {
                cDirs = cDirs.wrapping_add(1);
            }

            cbDirs = (cDirs.wrapping_add(1) as usize)
                .wrapping_mul(core::mem::size_of::<LPWSTR>() as usize) as DWORD;
            dirsW = SHAlloc(cbDirs as SIZE_T) as *mut LPWSTR;
            if dirsW.is_null() {
                break 'cleanup;
            }

            ZeroMemory(dirsW as *mut core::ffi::c_void, (cbDirs as SIZE_T) as _);
            iDir = 0;
            while iDir < cDirs {
                __SHCloneStrAtoW(dirsW.add(iDir as usize) as *mut LPWSTR, *dirs.add(iDir as usize));
                if (*dirsW.add(iDir as usize)).is_null() {
                    break 'cleanup;
                }
                iDir = iDir.wrapping_add(1);
            }
        }

        SHAnsiToUnicode(path, pathW.as_mut_ptr(), (_countof!(pathW)) as i32);

        ret = PathResolveW(pathW.as_mut_ptr(), dirsW as *mut LPCWSTR, flags);
        if ret != 0 {
            SHUnicodeToAnsi(pathW.as_mut_ptr() as LPCWSTR, path, (MAX_PATH) as INT);
        }
    }

    if !dirsW.is_null() {
        iDir = 0;
        while iDir < cDirs {
            SHFree((*dirsW.add(iDir as usize)).cast());
            iDir = iDir.wrapping_add(1);
        }
        SHFree((dirsW).cast());
    }
    ret
}

#[no_mangle]
pub unsafe extern "system" fn PathResolveW(path: LPWSTR, dirs: *mut LPCWSTR, flags: DWORD) -> BOOL {
    let mut dwWhich: DWORD = WHICH_DEFAULT;

    if (flags & PRF_DONTFINDLNK) != 0 {
        dwWhich &= !WHICH_LNK;
    }

    if (flags & PRF_VERIFYEXISTS) != 0 {
        SetLastError(ERROR_FILE_NOT_FOUND);
    }

    PathUnquoteSpacesW(path);

    if PathIsRootW(path as LPCWSTR) != 0 {
        if *path.add(0) == 0x005Cu16 && *path.add(1) == UNICODE_NULL {
            PathQualifyExW(
                path,
                if (flags & PRF_FIRSTDIRDEF) != 0 { *dirs } else { core::ptr::null::<WCHAR>() },
                0,
            );
        }

        if (flags & PRF_VERIFYEXISTS) != 0 {
            return PathFileExistsAndAttributesW(path as LPCWSTR, core::ptr::null_mut::<DWORD>());
        }

        return TRUE;
    }

    if PathIsFileSpecW(path as LPCWSTR) != 0 {
        if (flags & PRF_TRYPROGRAMEXTENSIONS) != 0
            && PathSearchOnExtensionsW(path, dirs, TRUE, dwWhich) != 0
        {
            return TRUE;
        }

        if PathFindOnPathW(path, dirs) == 0 {
            return FALSE;
        }
    } else {
        if PathIsURLW(path as LPCWSTR) != 0 {
            return FALSE;
        }

        PathQualifyExW(
            path,
            if (flags & PRF_FIRSTDIRDEF) != 0 { *dirs } else { core::ptr::null::<WCHAR>() },
            1,
        );

        if (flags & PRF_VERIFYEXISTS) == 0 {
            return TRUE;
        }

        if (flags & PRF_TRYPROGRAMEXTENSIONS) == 0
            || PathSearchOnExtensionsW(path, dirs, FALSE, dwWhich) == 0
        {
            if PathFileExistsAndAttributesW(path as LPCWSTR, core::ptr::null_mut::<DWORD>()) == 0 {
                return FALSE;
            }
        }
    }

    if cfg!(any()) {
        return TRUE;
    }

    if (flags & PRF_REQUIREABSOLUTE) == 0 || PathIsAbsoluteW(path as LPCWSTR) != 0 {
        return TRUE;
    }

    if PathMakeAbsoluteW(path) == 0 {
        return FALSE;
    }

    PathFileExistsAndAttributesW(path as LPCWSTR, core::ptr::null_mut::<DWORD>())
}
#[no_mangle]
pub unsafe extern "system" fn PathResolveAW(path: LPVOID, paths: *mut LPCVOID, flags: DWORD) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return PathResolveW(path as LPWSTR, paths as *mut LPCWSTR, flags);
    } else {
        return PathResolveA(path as LPSTR, paths as *mut LPCSTR, flags);
    }
}
unsafe extern "C" fn PathProcessCommandA(
    lpszPath: LPCSTR,
    lpszBuff: LPSTR,
    dwBuffSize: DWORD,
    dwFlags: DWORD,
) -> LONG {
    if lpszPath.is_null() {
        return -1;
    }
    if !lpszBuff.is_null() {
        strcpy(
            lpszBuff as *mut core::ffi::c_char,
            lpszPath as *const core::ffi::c_char,
        );
    }
    return strlen(lpszPath as *const core::ffi::c_char) as LONG;
}

#[no_mangle]
pub unsafe extern "system" fn PathProcessCommandAW(
    lpszPath: LPCVOID,
    lpszBuff: LPVOID,
    dwBuffSize: DWORD,
    dwFlags: DWORD,
) -> LONG {
    if SHELL_OsIsUnicode() != 0 {
        return PathProcessCommandW(
            lpszPath as PCWSTR,
            lpszBuff as PWSTR,
            dwBuffSize as INT,
            dwFlags,
        );
    }
    return PathProcessCommandA(lpszPath as LPCSTR, lpszBuff as LPSTR, dwBuffSize, dwFlags);
}
#[no_mangle]
pub unsafe extern "system" fn PathSetDlgItemPathAW(hDlg: HWND, id: ::core::ffi::c_int, pszPath: LPCVOID) {
    if SHELL_OsIsUnicode() != 0 {
        PathSetDlgItemPathW(hDlg, id, pszPath as LPCWSTR);
    } else {
        PathSetDlgItemPathA(hDlg, id, pszPath as LPCSTR);
    }
}
unsafe extern "C" fn impl_from_IApplicationDestinations(iface: *mut IApplicationDestinations) -> *mut IApplicationDestinationsImpl {
    (iface as *mut u8).sub(core::mem::offset_of!(IApplicationDestinationsImpl, IApplicationDestinations_iface)) as *mut IApplicationDestinationsImpl
}
unsafe extern "system" fn ApplicationDestinations_QueryInterface(iface: *mut IApplicationDestinations, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut IApplicationDestinationsImpl = impl_from_IApplicationDestinations(iface);

    if ppv.is_null() {
        return E_POINTER;
    }

    if IsEqualGUID(&raw const IID_IUnknown, riid) != false || IsEqualGUID(&raw const IID_IApplicationDestinations, riid) != false {
        *ppv = &raw mut (*This).IApplicationDestinations_iface as LPVOID;
        IUnknown_AddRef(*ppv as *mut IUnknown);

        return S_OK;
    }

    *ppv = core::ptr::null_mut();

    E_NOINTERFACE
}

unsafe extern "system" fn ApplicationDestinations_AddRef(iface: *mut IApplicationDestinations) -> ULONG {
    let This: *mut IApplicationDestinationsImpl = impl_from_IApplicationDestinations(iface);
    let ref_0: ULONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as ULONG;

    return ref_0;
}
unsafe extern "system" fn ApplicationDestinations_Release(iface: *mut IApplicationDestinations) -> ULONG {
    let This: *mut IApplicationDestinationsImpl = impl_from_IApplicationDestinations(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_ == 0 {
        free(This as *mut core::ffi::c_void);
    }

    return ref_;
}
unsafe extern "system" fn ApplicationDestinations_SetAppID(iface: *mut IApplicationDestinations, appid: PCWSTR) -> HRESULT {
    let _This: *mut IApplicationDestinationsImpl = impl_from_IApplicationDestinations(iface);
    let _ = appid;
    E_NOTIMPL
}
unsafe extern "system" fn ApplicationDestinations_RemoveDestination(iface: *mut IApplicationDestinations, punk: *mut IUnknown) -> HRESULT {
    let This: *mut IApplicationDestinationsImpl = impl_from_IApplicationDestinations(iface);
    let _ = (This, punk);

    return E_NOTIMPL;
}
unsafe extern "system" fn ApplicationDestinations_RemoveAllDestinations(iface: *mut IApplicationDestinations) -> HRESULT {
    let _This: *mut IApplicationDestinationsImpl = impl_from_IApplicationDestinations(iface);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "system" fn ApplicationDestinations_Constructor(outer: *mut IUnknown, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let mut This: *mut IApplicationDestinationsImpl;
    let mut hr: HRESULT;

    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }

    This = SHAlloc(core::mem::size_of::<IApplicationDestinationsImpl>() as SIZE_T) as *mut IApplicationDestinationsImpl;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IApplicationDestinations_iface.lpVtbl = &ApplicationDestinationsVtbl as *const _ as *mut IApplicationDestinationsVtbl;
    (*This).ref_ = 0;

    hr = IUnknown_QueryInterface(&raw mut (*This).IApplicationDestinations_iface as *mut IUnknown, riid, ppv);
    if hr < 0 {
        SHFree(This as LPVOID);
    }

    return hr;
}
unsafe extern "C" fn impl_from_IApplicationDocumentLists(iface: *mut IApplicationDocumentLists) -> *mut IApplicationDocumentListsImpl {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(IApplicationDocumentListsImpl, IApplicationDocumentLists_iface)) as *mut IApplicationDocumentListsImpl
}

unsafe extern "system" fn ApplicationDocumentLists_QueryInterface(iface: *mut IApplicationDocumentLists, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut IApplicationDocumentListsImpl = impl_from_IApplicationDocumentLists(iface);
    if ppv.is_null() {
        return E_POINTER;
    }
    if IsEqualGUID(&raw const IID_IUnknown, riid) || IsEqualGUID(&raw const IID_IApplicationDocumentLists, riid) {
        *ppv = &raw mut (*This).IApplicationDocumentLists_iface as LPVOID;
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }
    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn ApplicationDocumentLists_AddRef(iface: *mut IApplicationDocumentLists) -> ULONG {
    let This: *mut IApplicationDocumentListsImpl = impl_from_IApplicationDocumentLists(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut _) as ULONG;

    return ref_0;
}
unsafe extern "system" fn ApplicationDocumentLists_Release(iface: *mut IApplicationDocumentLists) -> ULONG {
    let This: *mut IApplicationDocumentListsImpl = impl_from_IApplicationDocumentLists(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 as ULONG {
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn ApplicationDocumentLists_SetAppID(iface: *mut IApplicationDocumentLists, appid: *const WCHAR) -> HRESULT {
    let This: *mut IApplicationDocumentListsImpl = impl_from_IApplicationDocumentLists(iface);
    FIXME!("(%p, %s) stub!\n", This, debugstr_w(appid));
    return E_NOTIMPL;
}

unsafe extern "system" fn ApplicationDocumentLists_GetList(
    iface: *mut IApplicationDocumentLists,
    list_type: APPDOCLISTTYPE,
    item_count: UINT,
    riid: *const IID,
    obj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut IApplicationDocumentListsImpl = impl_from_IApplicationDocumentLists(iface);
    FIXME!("(%p, %u, %u, %s, %p): stub\n", This, list_type as ::core::ffi::c_uint, item_count, debugstr_guid(riid as *const _GUID), obj);
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn ApplicationDocumentLists_Constructor(outer: *mut IUnknown, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let mut This: *mut IApplicationDocumentListsImpl = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    if !outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    This = SHAlloc(core::mem::size_of::<IApplicationDocumentListsImpl>() as SIZE_T) as *mut IApplicationDocumentListsImpl;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    (*This).IApplicationDocumentLists_iface.lpVtbl = &raw const ApplicationDocumentListsVtbl as *mut IApplicationDocumentListsVtbl;
    (*This).ref_ = 0;
    hr = IUnknown_QueryInterface(&raw mut (*This).IApplicationDocumentLists_iface as *mut IUnknown, riid, ppv as *mut *mut core::ffi::c_void);
    if hr < 0 {
        SHFree(This as LPVOID);
    }
    return hr;
}
unsafe extern "C" fn csidl_from_id(id: *const KNOWNFOLDERID) -> core::ffi::c_int {
    let mut i: core::ffi::c_int;
    i = 0;
    while i < ARRAY_SIZE!(CSIDL_Data) as core::ffi::c_int {
        if IsEqualGUID(CSIDL_Data[i as usize].id, id) != false {
            return i;
        }
        i += 1;
    }
    return -1;
}
#[no_mangle]
pub unsafe extern "C" fn SHGetSpecialFolderID(pszName: LPCWSTR) -> INT {
    let mut csidl: UINT = 0;
    while (csidl as usize) < CSIDL_Data.len() {
        let pData: *const CSIDL_DATA = &CSIDL_Data[csidl as usize] as *const CSIDL_DATA;
        if !(*pData).name.is_null()
            && lstrcmpiW(pszName, (*pData).name) == 0
        {
            return csidl as INT;
        }
        csidl = csidl.wrapping_add(1);
    }
    return -(1);
}
#[no_mangle]
pub unsafe extern "C" fn Shell_ParseSpecialFolder(pszStart: LPCWSTR, ppch: *mut LPWSTR, pcch: *mut INT) -> INT {
    let mut pszPath: LPCWSTR;
    let mut szPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let pchBackslash: LPCWSTR = StrChrW(pszStart, 0x005Cu16) as LPCWSTR;
    if !pchBackslash.is_null() {
        *ppch = pchBackslash.offset(1 as isize) as LPWSTR;
        *pcch = (pchBackslash.offset_from(pszStart) as INT) + 1;
        StrCpyNW(
            szPath.as_mut_ptr(),
            pszStart,
            min(*pcch as usize, (_countof!(szPath)) as _) as INT,
        );
        pszPath = szPath.as_ptr() as LPCWSTR;
    } else {
        *ppch = core::ptr::null_mut();
        *pcch = lstrlenW(pszStart) as INT;
        pszPath = pszStart;
    }

    SHGetSpecialFolderID(pszPath)
}
unsafe extern "C" fn _SHGetUserShellFolderPath(rootKey: HKEY, hToken: HANDLE, userPrefix: LPCWSTR, value: LPCWSTR, path: LPWSTR) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut shellFolderPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut userShellFolderPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut pShellFolderPath: LPCWSTR;
    let mut pUserShellFolderPath: LPCWSTR;
    let mut userShellFolderKey: HKEY = core::ptr::null_mut();
    let mut shellFolderKey: HKEY = core::ptr::null_mut();
    let mut dwType: DWORD = 0;
    let mut dwPathLen: DWORD;

    if !userPrefix.is_null() {
        lstrcpyW(shellFolderPath.as_mut_ptr(), userPrefix);
        PathAddBackslashW(shellFolderPath.as_mut_ptr());
        lstrcatW(shellFolderPath.as_mut_ptr(), CPP_COM_WSTR_D768EFB399CC.as_ptr());
        pShellFolderPath = shellFolderPath.as_ptr();
        lstrcpyW(userShellFolderPath.as_mut_ptr(), userPrefix);
        PathAddBackslashW(userShellFolderPath.as_mut_ptr());
        lstrcatW(userShellFolderPath.as_mut_ptr(), CPP_COM_WSTR_85531D0A5BB0.as_ptr());
        pUserShellFolderPath = userShellFolderPath.as_ptr();
    } else {
        pUserShellFolderPath = CPP_COM_WSTR_85531D0A5BB0.as_ptr();
        pShellFolderPath = CPP_COM_WSTR_D768EFB399CC.as_ptr();
    }

    if RegCreateKeyW(rootKey, pShellFolderPath, core::ptr::addr_of_mut!(shellFolderKey)) != 0 {
        return E_FAIL;
    }
    if RegCreateKeyW(rootKey, pUserShellFolderPath, core::ptr::addr_of_mut!(userShellFolderKey)) != 0 {
        RegCloseKey(shellFolderKey);
        return E_FAIL;
    }

    dwPathLen = (MAX_PATH as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
    'end: {
    if RegQueryValueExW(
        userShellFolderKey,
        value,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(dwType),
        path as LPBYTE,
        core::ptr::addr_of_mut!(dwPathLen),
    ) == 0
        && (dwType == REG_EXPAND_SZ || dwType == REG_SZ)
    {
        *path.offset((dwPathLen as usize / core::mem::size_of::<WCHAR>()) as isize) = '\0' as WCHAR;
        if dwType == REG_EXPAND_SZ && *path.offset(0 as isize) == '%' as WCHAR {
            let mut szTemp: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

            hr = _SHExpandEnvironmentStrings(hToken, path, szTemp.as_mut_ptr(), _countof!(szTemp));
            if hr < 0 {
                break 'end;
            }
            lstrcpynW(path, szTemp.as_ptr(), (MAX_PATH as i32));
        }
        // "Shell Folders" is a copy for old programs. An ordinary user may not write the one for
        // everybody, and the path was found all the same. The C fails instead.
        RegSetValueExW(
            shellFolderKey,
            value,
            0,
            REG_SZ,
            path as LPBYTE,
            ((lstrlenW(path) + 1) as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
        );
        hr = S_OK;
    } else {
        hr = E_FAIL;
    }
    }
    RegCloseKey(shellFolderKey);
    RegCloseKey(userShellFolderKey);
    return hr;
}
unsafe extern "C" fn append_relative_path(folder: BYTE, pszPath: *mut WCHAR) {
    if !CSIDL_Data[folder as usize].path.is_null() {
        PathAddBackslashW(pszPath as PWSTR);
        lstrcatW(pszPath as PWSTR, CSIDL_Data[folder as usize].path as PCWSTR);
    } else if !CSIDL_Data[folder as usize].def_path.is_null() {
        PathAddBackslashW(pszPath as PWSTR);
        lstrcatW(pszPath as PWSTR, CSIDL_Data[folder as usize].def_path as PCWSTR);
    }
}
unsafe extern "C" fn _SHGetDefaultValue(hToken: HANDLE, mut folder: BYTE, pszPath: LPWSTR) -> HRESULT {
    let mut hr: HRESULT = 0;

    if folder as usize >= CSIDL_Data.len() {
        return E_INVALIDARG;
    }

    if pszPath.is_null() {
        return E_INVALIDARG;
    }

    if !hToken.is_null() && hToken != (-(1 as isize)) as HANDLE {
    }

    if is_win64 == 0 {
        let mut is_wow64: BOOL = 0;
        let f = folder as ::core::ffi::c_int;
        if f == (CSIDL_PROGRAM_FILES as i32) || f == (CSIDL_PROGRAM_FILESX86 as i32) {
            IsWow64Process(GetCurrentProcess(), &mut is_wow64);
            folder = (if is_wow64 != 0 { CSIDL_PROGRAM_FILESX86 } else { CSIDL_PROGRAM_FILES }) as BYTE;
        } else if f == (CSIDL_PROGRAM_FILES_COMMON as i32) || f == (CSIDL_PROGRAM_FILES_COMMONX86 as i32) {
            IsWow64Process(GetCurrentProcess(), &mut is_wow64);
            folder = (if is_wow64 != 0 { CSIDL_PROGRAM_FILES_COMMONX86 } else { CSIDL_PROGRAM_FILES_COMMON }) as BYTE;
        }
    }

    if CSIDL_Data[folder as usize].parent.is_null() {
        let t = CSIDL_Data[folder as usize].r#type as ::core::ffi::c_uint;
        if t == CSIDL_Type_User as ::core::ffi::c_uint {
            lstrcpyW(pszPath, CPP_COM_WSTR_260407930D4E.as_ptr());
        } else if t == CSIDL_Type_AllUsers as ::core::ffi::c_uint {
            lstrcpyW(pszPath, CPP_COM_WSTR_FB1BA12A9AF9.as_ptr());
        } else if t == CSIDL_Type_ProgramData as ::core::ffi::c_uint {
            lstrcpyW(pszPath, CPP_COM_WSTR_D1B3DE064948.as_ptr());
        } else if t == CSIDL_Type_CurrVer as ::core::ffi::c_uint {
            lstrcpyW(pszPath, CPP_COM_WSTR_E9AA06EC8064.as_ptr());
        }
        hr = S_OK;
    } else {
        hr = _SHGetDefaultValue(
            core::ptr::null_mut(),
            csidl_from_id(CSIDL_Data[folder as usize].parent) as BYTE,
            pszPath,
        );
    }

    if hr >= 0 {
        append_relative_path(folder, pszPath);
    }

    return hr;
}
unsafe extern "C" fn _SHGetCurrentVersionPath(dwFlags: DWORD, folder: BYTE, pszPath: LPWSTR) -> HRESULT {
    let mut hr: HRESULT = 0;

    if folder as usize >= CSIDL_Data.len() {
        return E_INVALIDARG;
    }
    if CSIDL_Data[folder as usize].r#type as ::core::ffi::c_uint
        != CSIDL_Type_CurrVer as ::core::ffi::c_uint
    {
        return E_INVALIDARG;
    }
    if pszPath.is_null() {
        return E_INVALIDARG;
    }

    if dwFlags & SHGFP_TYPE_DEFAULT as DWORD != 0 {
        hr = _SHGetDefaultValue(core::ptr::null_mut(), folder, pszPath);
    } else {
        let mut hKey: HKEY = core::ptr::null_mut();

        if RegCreateKeyW(
            HKEY_LOCAL_MACHINE,
            CPP_COM_WSTR_68E28D3C53FC.as_ptr(),
            &mut hKey,
        ) != 0
        {
            hr = E_FAIL;
        } else {
            let mut dwType: DWORD = 0;
            let mut dwPathLen: DWORD =
                (MAX_PATH as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;

            if RegQueryValueExW(
                hKey,
                CSIDL_Data[folder as usize].value as LPCWSTR,
                core::ptr::null_mut(),
                &mut dwType,
                pszPath as LPBYTE,
                &mut dwPathLen,
            ) != 0
                || (dwType != REG_SZ as DWORD
                    && dwType != REG_EXPAND_SZ as DWORD)
            {
                hr = _SHGetDefaultValue(core::ptr::null_mut(), folder, pszPath);
                dwType = REG_EXPAND_SZ as DWORD;

                let folder_i = folder as ::core::ffi::c_int;
                let mut skip_set = false;
                if folder_i == (CSIDL_PROGRAM_FILESX86 as i32) || folder_i == (CSIDL_PROGRAM_FILES_COMMONX86 as i32) {
                    /* these two should never be set on 32-bit setups */
                    if is_win64 == 0 {
                        let mut is_wow64: BOOL = 0;
                        IsWow64Process(GetCurrentProcess(), &mut is_wow64);
                        if is_wow64 == 0 {
                            skip_set = true;
                        }
                    }
                }
                if !skip_set {
                    RegSetValueExW(
                        hKey,
                        CSIDL_Data[folder as usize].value as LPCWSTR,
                        0 as DWORD,
                        dwType,
                        pszPath as LPBYTE,
                        ((lstrlenW(pszPath as LPCWSTR)
                            + 1 as ::core::ffi::c_int)
                            as usize)
                            .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
                    );
                }
            } else {
                *pszPath.add((dwPathLen as usize) / core::mem::size_of::<WCHAR>()) = 0;
                hr = S_OK;
            }
            RegCloseKey(hKey);
        }
    }

    return hr;
}
unsafe extern "C" fn _GetUserSidStringFromToken(Token: HANDLE) -> LPWSTR {
    let mut InfoBuffer: [core::ffi::c_char; 64] = [0 as core::ffi::c_char; 64];
    let mut UserInfo: PTOKEN_USER = core::ptr::null_mut();
    let mut InfoSize: DWORD = 0;
    let mut SidStr: LPWSTR = core::ptr::null_mut();

    UserInfo = InfoBuffer.as_mut_ptr() as PTOKEN_USER;
    if GetTokenInformation(Token, TokenUser, InfoBuffer.as_mut_ptr() as PVOID,
                              core::mem::size_of::<[core::ffi::c_char; 64]>() as DWORD,
                              &mut InfoSize) == 0
    {
        if GetLastError() != ERROR_INSUFFICIENT_BUFFER as DWORD {
            return core::ptr::null_mut();
        }
        UserInfo = malloc(InfoSize as size_t) as PTOKEN_USER;
        if UserInfo.is_null() {
            return core::ptr::null_mut();
        }
        if GetTokenInformation(Token, TokenUser, UserInfo as PVOID, InfoSize,
                                  &mut InfoSize) == 0
        {
            free(UserInfo as *mut core::ffi::c_void);
            return core::ptr::null_mut();
        }
    }

    if ConvertSidToStringSidW((*UserInfo).User.Sid, &mut SidStr) == 0 {
        SidStr = core::ptr::null_mut();
    }

    if UserInfo != InfoBuffer.as_mut_ptr() as PTOKEN_USER {
        free(UserInfo as *mut core::ffi::c_void);
    }

    SidStr
}
unsafe extern "C" fn _SHGetUserProfilePath(hToken: HANDLE, dwFlags: DWORD, folder: BYTE, pszPath: LPWSTR) -> HRESULT {
    let mut szValueName: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut buffer: [WCHAR; 40] = [0; 40];
    let mut hr: HRESULT = 0;

    TRACE!("%p,0x%08lx,0x%02x,%p\n", hToken, dwFlags, folder as ::core::ffi::c_int, pszPath);

    if folder as usize >= CSIDL_Data.len() {
        return E_INVALIDARG;
    }
    if CSIDL_Data[folder as usize].r#type != CSIDL_Type_User {
        return E_INVALIDARG;
    }
    if pszPath.is_null() {
        return E_INVALIDARG;
    }

    'error: {
        if dwFlags & SHGFP_TYPE_DEFAULT as DWORD != 0 {
            hr = _SHGetDefaultValue(hToken, folder, pszPath);
        } else {
            // C: `DefaultW[] = L".Default"`, 9 WCHARs with its NUL.
            static mut DefaultW_storage: [WCHAR; 9] = CPP_COM_WSTR_002A542757EB;
            let DefaultW: *const WCHAR = DefaultW_storage.as_ptr();
            let mut userPrefix: LPCWSTR = core::ptr::null::<WCHAR>();
            let mut hRootKey: HKEY = core::ptr::null_mut();

            if hToken == (-(1 as isize)) as HANDLE {
                hRootKey = HKEY_USERS;
                userPrefix = DefaultW;
            } else if hToken.is_null() {
                hRootKey = HKEY_CURRENT_USER;
            } else {
                hRootKey = HKEY_USERS;
                userPrefix = _GetUserSidStringFromToken(hToken) as LPCWSTR;
                if userPrefix.is_null() {
                    hr = E_FAIL;
                    break 'error;
                }
            }

            szValueName = CSIDL_Data[folder as usize].value;
            if szValueName.is_null() {
                StringFromGUID2(
                    (CSIDL_Data[folder as usize].id as *const GUID).cast(),
                    buffer.as_mut_ptr() as LPOLESTR,
                    39 as INT,
                );
                szValueName = buffer.as_ptr().add(0 as usize);
            }

            hr = _SHGetUserShellFolderPath(hRootKey, hToken, userPrefix, szValueName as LPCWSTR, pszPath);
            if hr < 0 && hRootKey != HKEY_LOCAL_MACHINE {
                hr = _SHGetUserShellFolderPath(
                    HKEY_LOCAL_MACHINE,
                    hToken,
                    core::ptr::null::<WCHAR>(),
                    szValueName as LPCWSTR,
                    pszPath,
                );
            }
            if hr < 0 {
                hr = _SHGetDefaultValue(hToken, folder, pszPath);
            }
            if userPrefix != core::ptr::null::<WCHAR>() && userPrefix != DefaultW {
                LocalFree(userPrefix as HLOCAL);
            }
        }
    }

    TRACE!("returning 0x%08lx (output path is %s)\n", hr, debugstr_w(pszPath as *const WCHAR));
    hr
}
unsafe extern "C" fn _SHGetAllUsersProfilePath(dwFlags: DWORD, folder: BYTE, pszPath: LPWSTR) -> HRESULT {
    let mut hr: HRESULT;
    if folder as usize >= CSIDL_Data.len() {
        return E_INVALIDARG;
    }
    if (CSIDL_Data[folder as usize].r#type as u32) != (CSIDL_Type_AllUsers as u32)
        && (CSIDL_Data[folder as usize].r#type as u32) != (CSIDL_Type_ProgramData as u32)
    {
        return E_INVALIDARG;
    }
    if pszPath.is_null() {
        return E_INVALIDARG;
    }
    if (dwFlags & (SHGFP_TYPE_DEFAULT as DWORD)) != 0 {
        hr = _SHGetDefaultValue(core::ptr::null_mut(), folder, pszPath);
    } else {
        hr = _SHGetUserShellFolderPath(
            HKEY_LOCAL_MACHINE,
            core::ptr::null_mut(),
            core::ptr::null(),
            CSIDL_Data[folder as usize].value as LPCWSTR,
            pszPath,
        );
        if hr < 0 {
            hr = _SHGetDefaultValue(core::ptr::null_mut(), folder, pszPath);
        }
    }
    return hr;
}
unsafe extern "C" fn _SHOpenProfilesKey(pKey: PHKEY) -> HRESULT {
    // For reading: that is all a lookup needs and all an ordinary user gets. The C creates the
    // key with KEY_ALL_ACCESS, so every folder below %USERPROFILE% failed for such a user.
    let lRet: LONG = RegOpenKeyExW(
        HKEY_LOCAL_MACHINE,
        CPP_COM_WSTR_5A617BEA70D1.as_ptr() as LPCWSTR,
        0,
        KEY_READ as REGSAM,
        pKey,
    ) as LONG;
    return HRESULT_FROM_WIN32((lRet as core::ffi::c_ulong) as LONG);
}
unsafe extern "C" fn _SHGetProfilesValue(profilesKey: HKEY, szValueName: LPCWSTR, szValue: LPWSTR, szDefault: LPCWSTR) -> HRESULT {
    let mut hr: HRESULT;
    let mut type_0: DWORD = 0;
    let mut dwPathLen: DWORD = ((MAX_PATH as usize) * core::mem::size_of::<WCHAR>()) as DWORD;
    let mut lRet: LONG;
    lRet = RegQueryValueExW(
        profilesKey,
        szValueName,
        core::ptr::null_mut(),
        &mut type_0,
        szValue as LPBYTE,
        &mut dwPathLen,
    ) as LONG;
    if lRet == 0
        && (type_0 == REG_SZ || type_0 == REG_EXPAND_SZ)
        && dwPathLen != 0
        && *szValue != 0
    {
        dwPathLen /= core::mem::size_of::<WCHAR>() as DWORD;
        *szValue.add(dwPathLen as usize) = 0;
        hr = S_OK;
    } else {
        lstrcpynW(szValue, szDefault, (MAX_PATH as i32));
        // The C also stores the default, which only an administrator can.
        hr = S_OK;
    }
    hr
}
unsafe extern "C" fn _SHExpandEnvironmentStrings(hToken: HANDLE, szSrc: LPCWSTR, szDest: LPWSTR, cchDest: DWORD) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut szTemp: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut szProfilesPrefix: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut key: HKEY = core::ptr::null_mut();

    if szSrc.is_null() || szDest.is_null() {
        return E_INVALIDARG;
    }

    if *szSrc.offset(0 as isize) != '%' as WCHAR {
        lstrcpyW(szDest, szSrc);
        hr = S_OK;
    } else {
        hr = _SHOpenProfilesKey(&mut key);
        if hr >= 0 {
            let mut def_val: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
            GetSystemDirectoryW(def_val.as_mut_ptr(), MAX_PATH);
            lstrcpyW(
                def_val.as_mut_ptr().offset(3 as isize),
                CPP_COM_WSTR_89DE3A7E73BD.as_ptr(),
            );
            hr = _SHGetProfilesValue(
                key,
                CPP_COM_WSTR_87634FBD69A7.as_ptr(),
                szProfilesPrefix.as_mut_ptr(),
                def_val.as_ptr(),
            );
        }

        *szDest = 0 as WCHAR;
        lstrcpyW(szTemp.as_mut_ptr(), szSrc);
        while hr >= 0 && szTemp[0 as usize] == '%' as WCHAR {
            let mut take_fallback = false;
            let mut matched = true;
            if wcsnicmp(
                szTemp.as_mut_ptr(),
                CPP_COM_WSTR_F1D925D4029C.as_ptr(),
                lstrlenW(CPP_COM_WSTR_F1D925D4029C.as_ptr()) as usize,
            ) == 0
            {
                let mut cchSize: DWORD = cchDest;
                if GetAllUsersProfileDirectoryW(szDest, &mut cchSize) == 0 {
                    take_fallback = true;
                } else {
                    PathAppendW(
                        szDest,
                        szTemp
                            .as_mut_ptr()
                            .offset(lstrlenW(CPP_COM_WSTR_F1D925D4029C.as_ptr()) as isize),
                    );
                }
            } else if wcsnicmp(
                szTemp.as_mut_ptr(),
                CPP_COM_WSTR_FB1BA12A9AF9.as_ptr(),
                lstrlenW(CPP_COM_WSTR_FB1BA12A9AF9.as_ptr()) as usize,
            ) == 0
            {
                let mut szAllUsers: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
                let mut def_val: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

                GetSystemDirectoryW(def_val.as_mut_ptr(), MAX_PATH);
                lstrcpyW(
                    def_val.as_mut_ptr().offset(3 as isize),
                    CPP_COM_WSTR_14768D17992A.as_ptr(),
                );

                hr = _SHGetProfilesValue(
                    key,
                    CPP_COM_WSTR_B02354C654AE.as_ptr(),
                    szAllUsers.as_mut_ptr(),
                    def_val.as_ptr(),
                );
                PathAppendW(szDest, szAllUsers.as_ptr());
                PathAppendW(
                    szDest,
                    szTemp
                        .as_mut_ptr()
                        .offset(lstrlenW(CPP_COM_WSTR_FB1BA12A9AF9.as_ptr()) as isize),
                );
            } else if wcsnicmp(
                szTemp.as_mut_ptr(),
                CPP_COM_WSTR_D1B3DE064948.as_ptr(),
                lstrlenW(CPP_COM_WSTR_D1B3DE064948.as_ptr()) as usize,
            ) == 0
            {
                let mut szProgramData: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
                let mut def_val: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
                let mut shellFolderKey: HKEY = core::ptr::null_mut();
                let mut dwType: DWORD = 0;
                let mut dwPathLen: DWORD = core::mem::size_of_val(&def_val) as DWORD;
                let mut in_registry: BOOL = FALSE as BOOL;

                if RegCreateKeyW(
                    HKEY_LOCAL_MACHINE,
                    CPP_COM_WSTR_D768EFB399CC.as_ptr(),
                    &mut shellFolderKey,
                ) == 0
                {
                    if RegQueryValueExW(
                        shellFolderKey,
                        CPP_COM_WSTR_3AC0AD5FE540.as_ptr(),
                        core::ptr::null_mut(),
                        &mut dwType,
                        def_val.as_mut_ptr() as LPBYTE,
                        &mut dwPathLen,
                    ) == 0
                        && (dwType == REG_EXPAND_SZ as DWORD
                            || dwType == REG_SZ as DWORD)
                    {
                        in_registry = TRUE as BOOL;
                    }

                    RegCloseKey(shellFolderKey);
                }

                if in_registry == 0 {
                    GetSystemDirectoryW(def_val.as_mut_ptr(), MAX_PATH);
                    lstrcpyW(
                        def_val.as_mut_ptr().offset(3 as isize),
                        CPP_COM_WSTR_2351DD75AB06.as_ptr(),
                    );
                }

                hr = _SHGetProfilesValue(
                    key,
                    CPP_COM_WSTR_2351DD75AB06.as_ptr(),
                    szProgramData.as_mut_ptr(),
                    def_val.as_ptr(),
                );
                PathAppendW(szDest, szProgramData.as_ptr());
                PathAppendW(
                    szDest,
                    szTemp
                        .as_mut_ptr()
                        .offset(lstrlenW(CPP_COM_WSTR_D1B3DE064948.as_ptr()) as isize),
                );
            } else if wcsnicmp(
                szTemp.as_mut_ptr(),
                CPP_COM_WSTR_260407930D4E.as_ptr(),
                lstrlenW(CPP_COM_WSTR_260407930D4E.as_ptr()) as usize,
            ) == 0
            {
                let mut cchSize: DWORD = cchDest;
                if SHELL_GetUserProfileDirectoryW(hToken, szDest, &mut cchSize) == 0 {
                    take_fallback = true;
                } else {
                    PathAppendW(
                        szDest,
                        szTemp
                            .as_mut_ptr()
                            .offset(lstrlenW(CPP_COM_WSTR_260407930D4E.as_ptr()) as isize),
                    );
                }
            } else if wcsnicmp(
                szTemp.as_mut_ptr(),
                CPP_COM_WSTR_E9AA06EC8064.as_ptr(),
                lstrlenW(CPP_COM_WSTR_E9AA06EC8064.as_ptr()) as usize,
            ) == 0
            {
                if GetSystemDirectoryW(szDest, cchDest as UINT) == 0 {
                    take_fallback = true;
                } else {
                    lstrcpyW(
                        szDest.offset(3 as isize),
                        szTemp.as_mut_ptr().offset(
                            lstrlenW(CPP_COM_WSTR_E9AA06EC8064.as_ptr()) as isize
                                + 1 as isize,
                        ),
                    );
                }
            } else {
                matched = false;
            }

            if take_fallback || !matched {
                let ret: DWORD = (SHExpandEnvironmentStringsForUserW(hToken, szTemp.as_mut_ptr(), szDest, cchDest)) as DWORD;

                if ret > cchDest {
                    hr = E_NOT_SUFFICIENT_BUFFER;
                } else if ret == 0 as DWORD {
                    hr = HRESULT_FROM_WIN32((GetLastError()) as LONG);
                } else if wcscmp(szTemp.as_ptr(), szDest) == 0 {
                    break;
                }
            }
            if hr >= 0 {
                lstrcpyW(szTemp.as_mut_ptr(), szDest);
            }
        }
    }

    if !key.is_null() {
        RegCloseKey(key);
    }

    TRACE!("returning 0x%08lx (input was %s, output is %s)\n", hr, debugstr_w(szSrc as *const WCHAR), debugstr_w(szDest as *const WCHAR));
    hr
}

#[no_mangle]
pub unsafe extern "system" fn SHGetFolderPathW(
    hwndOwner: HWND,
    nFolder: ::core::ffi::c_int,
    hToken: HANDLE,
    dwFlags: DWORD,
    pszPath: LPWSTR,
) -> HRESULT {
    let mut hr: HRESULT = SHGetFolderPathAndSubDirW(
        hwndOwner,
        nFolder,
        hToken,
        dwFlags,
        core::ptr::null(),
        pszPath,
    );
    if HRESULT_FROM_WIN32((ERROR_PATH_NOT_FOUND) as LONG) == hr {
        hr = HRESULT_FROM_WIN32((ERROR_FILE_NOT_FOUND) as LONG);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn SHGetFolderPathAndSubDirA(
    hwndOwner: HWND,
    nFolder: ::core::ffi::c_int,
    hToken: HANDLE,
    dwFlags: DWORD,
    pszSubPath: LPCSTR,
    pszPath: LPSTR,
) -> HRESULT {
    let mut length: ::core::ffi::c_int = 0;
    let mut hr: HRESULT = S_OK;
    let mut pszSubPathW: LPWSTR = core::ptr::null_mut();
    let mut pszPathW: LPWSTR = core::ptr::null_mut();

    'cleanup: {
        if !pszPath.is_null() {
            pszPathW = malloc((MAX_PATH as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
            if pszPathW.is_null() {
                hr = HRESULT_FROM_WIN32((ERROR_NOT_ENOUGH_MEMORY) as LONG);
                break 'cleanup;
            }
        }

        if !pszSubPath.is_null() && (*pszSubPath.offset(0 as isize)) as ::core::ffi::c_int != 0 {
            length = MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                pszSubPath,
                -(1 as ::core::ffi::c_int),
                core::ptr::null_mut(),
                0 as ::core::ffi::c_int,
            );
            pszSubPathW = malloc((length as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
            if pszSubPathW.is_null() {
                hr = HRESULT_FROM_WIN32((ERROR_NOT_ENOUGH_MEMORY) as LONG);
                break 'cleanup;
            }
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                pszSubPath,
                -(1 as ::core::ffi::c_int),
                pszSubPathW,
                length,
            );
        }

        hr = SHGetFolderPathAndSubDirW(hwndOwner, nFolder, hToken, dwFlags, pszSubPathW as LPCWSTR, pszPathW);

        if hr >= (0 as HRESULT) && !pszPath.is_null() {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                pszPathW as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                pszPath,
                MAX_PATH as ::core::ffi::c_int,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
        }
    }

    free(pszPathW as *mut ::core::ffi::c_void);
    free(pszSubPathW as *mut ::core::ffi::c_void);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn SHGetFolderPathAndSubDirW(
    hwndOwner: HWND,
    nFolder: ::core::ffi::c_int,
    hToken: HANDLE,
    dwFlags: DWORD,
    pszSubPath: LPCWSTR,
    pszPath: LPWSTR,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut szBuildPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut szTemp: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let folder: DWORD = (nFolder as DWORD) & CSIDL_FOLDER_MASK;
    let mut type_0: CSIDL_Type;
    let mut ret: ::core::ffi::c_int;

    TRACE!("%p,%#x,%p,%#lx,%s,%p\n", hwndOwner, nFolder, hToken, dwFlags, debugstr_w(pszSubPath as *const WCHAR), pszPath);

    if !pszPath.is_null() {
        *pszPath = 0 as WCHAR;
    }

    if folder as usize >= CSIDL_Data.len() {
        return E_INVALIDARG;
    }
    if (SHGFP_TYPE_CURRENT != dwFlags) && (SHGFP_TYPE_DEFAULT != dwFlags) {
        return E_INVALIDARG;
    }
    szTemp[0 as usize] = 0;
    type_0 = CSIDL_Data[folder as usize].r#type;
    match type_0 {
        CSIDL_Type_Disallowed => {
            hr = E_INVALIDARG;
        }
        CSIDL_Type_NonExistent => {
            hr = S_FALSE;
        }
        CSIDL_Type_WindowsPath => {
            GetWindowsDirectoryW(szTemp.as_mut_ptr(), MAX_PATH);
            append_relative_path(folder as BYTE, szTemp.as_mut_ptr());
            hr = S_OK;
        }
        CSIDL_Type_SystemPath => {
            GetSystemDirectoryW(szTemp.as_mut_ptr(), MAX_PATH);
            append_relative_path(folder as BYTE, szTemp.as_mut_ptr());
            hr = S_OK;
        }
        CSIDL_Type_SystemX86Path => {
            if GetSystemWow64DirectoryW(szTemp.as_mut_ptr(), MAX_PATH) == 0 {
                GetSystemDirectoryW(szTemp.as_mut_ptr(), MAX_PATH);
            }
            append_relative_path(folder as BYTE, szTemp.as_mut_ptr());
            hr = S_OK;
        }
        CSIDL_Type_CurrVer => {
            hr = _SHGetCurrentVersionPath(dwFlags, folder as BYTE, szTemp.as_mut_ptr());
        }
        CSIDL_Type_User => {
            hr = _SHGetUserProfilePath(hToken, dwFlags, folder as BYTE, szTemp.as_mut_ptr());
        }
        CSIDL_Type_AllUsers | CSIDL_Type_ProgramData => {
            hr = _SHGetAllUsersProfilePath(dwFlags, folder as BYTE, szTemp.as_mut_ptr());
        }
        _ => {
            FIXME!("bogus type %d, please fix\n", type_0 as ::core::ffi::c_uint);
            hr = E_INVALIDARG;
        }
    }

    if szTemp[0] == ('%' as WCHAR) {
        hr = _SHExpandEnvironmentStrings(
            hToken,
            szTemp.as_ptr(),
            szBuildPath.as_mut_ptr(),
            _countof!(szBuildPath) as DWORD,
        );
    } else {
        lstrcpyW(szBuildPath.as_mut_ptr(), szTemp.as_ptr());
    }

    'end: {
        if hr < 0 {
            break 'end;
        }

        if !pszSubPath.is_null() {
            if MAX_PATH
                < ((lstrlenW(szBuildPath.as_ptr())
                    + lstrlenW(pszSubPath)
                    + 2)) as u32
            {
                hr = HRESULT_FROM_WIN32((ERROR_FILENAME_EXCED_RANGE) as LONG);
                break 'end;
            }
            PathAppendW(szBuildPath.as_mut_ptr(), pszSubPath);
            PathRemoveBackslashW(szBuildPath.as_mut_ptr());
        }

        if (hr >= 0) && !pszPath.is_null() {
            lstrcpyW(pszPath, szBuildPath.as_ptr());
        }

        if (nFolder & (CSIDL_FLAG_DONT_VERIFY as i32)) != 0 {
            break 'end;
        }

        if PathFileExistsW(szBuildPath.as_ptr()) != 0 {
            break 'end;
        }

        if (nFolder & (CSIDL_FLAG_CREATE as i32)) == 0 {
            hr = HRESULT_FROM_WIN32((ERROR_PATH_NOT_FOUND) as LONG);
            break 'end;
        }

        ret = SHCreateDirectoryExW(hwndOwner, szBuildPath.as_ptr(), core::ptr::null_mut());
        if ret != 0 && ret != ERROR_ALREADY_EXISTS as INT {
            ERR!("Failed to create directory %s.\n", debugstr_w(szBuildPath.as_mut_ptr()));
            hr = E_FAIL;
            break 'end;
        }
        TRACE!("Created missing system directory %s\n", debugstr_w(szBuildPath.as_mut_ptr()));
    }

    if (nFolder & (CSIDL_FLAG_CREATE as i32)) != 0 && CSIDL_Data[folder as usize].nShell32IconIndex != 0
    {
        let mut szIconLocation: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut dwAttributes: DWORD;

        dwAttributes = GetFileAttributesW(szBuildPath.as_ptr());
        dwAttributes |= FILE_ATTRIBUTE_READONLY;
        SetFileAttributesW(szBuildPath.as_ptr(), dwAttributes);

        PathAppendW(szBuildPath.as_mut_ptr(), CPP_COM_WSTR_A5DBFDEBD401.as_ptr());

        strsafe_rust::StringCchPrintfW!(
            szIconLocation.as_mut_ptr(),
            _countof!(szIconLocation) as DWORD,
            CPP_COM_WSTR_41D1830397BA.as_ptr(),
            CSIDL_Data[folder as usize].nShell32IconIndex,
        );

        WritePrivateProfileStringW(
            CPP_COM_WSTR_932FF3CCC020.as_ptr(),
            CPP_COM_WSTR_F7C0A11AA10F.as_ptr(),
            szIconLocation.as_ptr(),
            szBuildPath.as_ptr(),
        );

        WritePrivateProfileStringW(
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null(),
            szBuildPath.as_ptr(),
        );

        dwAttributes = GetFileAttributesW(szBuildPath.as_ptr());
        dwAttributes |= FILE_ATTRIBUTE_SYSTEM | FILE_ATTRIBUTE_HIDDEN;
        SetFileAttributesW(szBuildPath.as_ptr(), dwAttributes);
    }

    TRACE!("returning 0x%08lx (final path is %s)\n", hr, debugstr_w(szBuildPath.as_mut_ptr()));

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn SHGetFolderPathA(
    hwndOwner: HWND,
    nFolder: ::core::ffi::c_int,
    hToken: HANDLE,
    dwFlags: DWORD,
    pszPath: LPSTR,
) -> HRESULT {
    let mut szTemp: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut hr: HRESULT;

    if !pszPath.is_null() {
        *pszPath = 0 as CHAR;
    }
    hr = SHGetFolderPathW(hwndOwner, nFolder, hToken, dwFlags, szTemp.as_mut_ptr() as LPWSTR);
    if (hr >= 0) && !pszPath.is_null() {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            szTemp.as_mut_ptr() as LPCWSTR,
            -1,
            pszPath,
            (MAX_PATH as i32),
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }

    hr
}
unsafe extern "C" fn _SHRegisterFolders(
    hRootKey: HKEY,
    hToken: HANDLE,
    szUserShellFolderPath: LPCWSTR,
    szShellFolderPath: LPCWSTR,
    folders: *const UINT,
    foldersLen: UINT,
) -> HRESULT {
    let mut szValueName: *const WCHAR = core::ptr::null();
    let mut buffer: [WCHAR; 40] = [0; 40];
    let mut i: UINT;
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut hr: HRESULT = S_OK;
    let mut hUserKey: HKEY = core::ptr::null_mut();
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut dwType: DWORD = 0;
    let mut dwPathLen: DWORD = 0;
    let mut ret: LONG;

    ret = RegCreateKeyW(hRootKey, szUserShellFolderPath, &mut hUserKey) as LONG;
    if ret != 0 {
        hr = HRESULT_FROM_WIN32((ret as ::core::ffi::c_ulong) as LONG);
    } else {
        ret = RegCreateKeyW(hRootKey, szShellFolderPath, &mut hKey) as LONG;
        if ret != 0 {
            hr = HRESULT_FROM_WIN32((ret as ::core::ffi::c_ulong) as LONG);
        }
    }
    i = 0;
    while hr >= 0 && i < foldersLen {
        dwPathLen = (MAX_PATH as DWORD) * (core::mem::size_of::<WCHAR>() as DWORD);

        let folder: UINT = *folders.add(i as usize);
        szValueName = CSIDL_Data[folder as usize].value;
        if szValueName.is_null()
            && CSIDL_Data[folder as usize].r#type as ::core::ffi::c_uint
                == CSIDL_Type_User as ::core::ffi::c_uint
        {
            StringFromGUID2(
                (CSIDL_Data[folder as usize].id as *const GUID).cast(),
                buffer.as_mut_ptr() as LPOLESTR,
                39 as INT,
            );
            szValueName = buffer.as_mut_ptr().add(0) as *const WCHAR;
        }

        if RegQueryValueExW(
            hUserKey,
            szValueName as LPCWSTR,
            core::ptr::null_mut(),
            &mut dwType,
            path.as_mut_ptr() as LPBYTE,
            &mut dwPathLen,
        ) != 0
            || (dwType != REG_SZ && dwType != REG_EXPAND_SZ)
        {
            path[0] = 0;
            if CSIDL_Data[folder as usize].r#type as ::core::ffi::c_uint
                == CSIDL_Type_User as ::core::ffi::c_uint
            {
                _SHGetUserProfilePath(
                    hToken,
                    SHGFP_TYPE_DEFAULT,
                    folder as BYTE,
                    path.as_mut_ptr() as LPWSTR,
                );
            } else if CSIDL_Data[folder as usize].r#type as ::core::ffi::c_uint
                == CSIDL_Type_AllUsers as ::core::ffi::c_uint
                || CSIDL_Data[folder as usize].r#type as ::core::ffi::c_uint
                    == CSIDL_Type_ProgramData as ::core::ffi::c_uint
            {
                _SHGetAllUsersProfilePath(
                    SHGFP_TYPE_DEFAULT,
                    folder as BYTE,
                    path.as_mut_ptr() as LPWSTR,
                );
            } else if CSIDL_Data[folder as usize].r#type as ::core::ffi::c_uint
                == CSIDL_Type_WindowsPath as ::core::ffi::c_uint
            {
                GetWindowsDirectoryW(path.as_mut_ptr() as LPWSTR, MAX_PATH);
                append_relative_path(folder as BYTE, path.as_mut_ptr());
            } else {
                hr = E_FAIL;
            }
            if path[0] != 0 {
                ret = RegSetValueExW(
                    hUserKey,
                    szValueName as LPCWSTR,
                    0,
                    REG_EXPAND_SZ,
                    path.as_ptr() as *const BYTE,
                    ((lstrlenW(path.as_ptr() as LPCWSTR) + 1)
                        as usize)
                        .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
                ) as LONG;
                if ret != 0 {
                    hr = HRESULT_FROM_WIN32((ret as ::core::ffi::c_ulong) as LONG);
                } else {
                    hr = SHGetFolderPathW(
                        core::ptr::null_mut(),
                        (folder | CSIDL_FLAG_CREATE) as ::core::ffi::c_int,
                        hToken,
                        SHGFP_TYPE_DEFAULT,
                        path.as_mut_ptr() as LPWSTR,
                    );
                    ret = RegSetValueExW(
                        hKey,
                        szValueName as LPCWSTR,
                        0,
                        REG_SZ,
                        path.as_ptr() as *const BYTE,
                        ((lstrlenW(path.as_ptr() as LPCWSTR)
                            + 1) as usize)
                            .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
                    ) as LONG;
                    if ret != 0 {
                        hr = HRESULT_FROM_WIN32((ret as ::core::ffi::c_ulong) as LONG);
                    }
                }
            }
        } else {
            SHGetFolderPathW(
                core::ptr::null_mut(),
                (folder | CSIDL_FLAG_CREATE) as ::core::ffi::c_int,
                hToken,
                SHGFP_TYPE_DEFAULT,
                path.as_mut_ptr() as LPWSTR,
            );
        }
        i = i.wrapping_add(1);
    }
    if !hUserKey.is_null() {
        RegCloseKey(hUserKey);
    }
    if !hKey.is_null() {
        RegCloseKey(hKey);
    }
    hr
}
unsafe extern "C" fn _SHRegisterUserShellFolders(bDefault: BOOL) -> HRESULT {
    static folders: [UINT; 27] = [
        CSIDL_PROGRAMS as UINT,
        CSIDL_PERSONAL as UINT,
        CSIDL_FAVORITES as UINT,
        CSIDL_APPDATA as UINT,
        CSIDL_STARTUP as UINT,
        CSIDL_RECENT as UINT,
        CSIDL_SENDTO as UINT,
        CSIDL_STARTMENU as UINT,
        CSIDL_MYMUSIC as UINT,
        CSIDL_MYVIDEO as UINT,
        CSIDL_DESKTOPDIRECTORY as UINT,
        CSIDL_NETHOOD as UINT,
        CSIDL_TEMPLATES as UINT,
        CSIDL_PRINTHOOD as UINT,
        CSIDL_LOCAL_APPDATA as UINT,
        CSIDL_INTERNET_CACHE as UINT,
        CSIDL_COOKIES as UINT,
        CSIDL_HISTORY as UINT,
        CSIDL_MYPICTURES as UINT,
        CSIDL_FONTS as UINT,
        CSIDL_ADMINTOOLS as UINT,
        CSIDL_CONTACTS as UINT,
        CSIDL_DOWNLOADS as UINT,
        CSIDL_LINKS as UINT,
        CSIDL_APPDATA_LOCALLOW as UINT,
        CSIDL_SAVED_GAMES as UINT,
        CSIDL_SEARCHES as UINT,
    ];
    let mut userShellFolderPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut shellFolderPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut pUserShellFolderPath: LPCWSTR;
    let mut pShellFolderPath: LPCWSTR;
    let mut hr: HRESULT = S_OK;
    let mut hRootKey: HKEY;
    let mut hToken: HANDLE;

    if bDefault != 0 {
        hToken = (-(1 as isize)) as HANDLE;
        hRootKey = HKEY_USERS;
        lstrcpyW(userShellFolderPath.as_mut_ptr(), CPP_COM_WSTR_002A542757EB.as_ptr());
        PathAddBackslashW(userShellFolderPath.as_mut_ptr());
        lstrcatW(userShellFolderPath.as_mut_ptr(), CPP_COM_WSTR_85531D0A5BB0.as_ptr());
        pUserShellFolderPath = userShellFolderPath.as_ptr();
        lstrcpyW(shellFolderPath.as_mut_ptr(), CPP_COM_WSTR_002A542757EB.as_ptr());
        PathAddBackslashW(shellFolderPath.as_mut_ptr());
        lstrcatW(shellFolderPath.as_mut_ptr(), CPP_COM_WSTR_D768EFB399CC.as_ptr());
        pShellFolderPath = shellFolderPath.as_ptr();
    } else {
        hToken = core::ptr::null_mut();
        hRootKey = HKEY_CURRENT_USER;
        pUserShellFolderPath = CPP_COM_WSTR_85531D0A5BB0.as_ptr();
        pShellFolderPath = CPP_COM_WSTR_D768EFB399CC.as_ptr();
    }

    hr = _SHRegisterFolders(hRootKey, hToken, pUserShellFolderPath,
     pShellFolderPath, folders.as_ptr(), ARRAY_SIZE!(folders));
    return hr;
}
unsafe extern "C" fn _SHRegisterCommonShellFolders() -> HRESULT {
    static FOLDERS: [UINT; 12] = [
        CSIDL_COMMON_STARTMENU as UINT,
        CSIDL_COMMON_PROGRAMS as UINT,
        CSIDL_COMMON_STARTUP as UINT,
        CSIDL_COMMON_DESKTOPDIRECTORY as UINT,
        CSIDL_COMMON_FAVORITES as UINT,
        CSIDL_COMMON_APPDATA as UINT,
        CSIDL_COMMON_TEMPLATES as UINT,
        CSIDL_COMMON_DOCUMENTS as UINT,
        CSIDL_COMMON_ADMINTOOLS as UINT,
        CSIDL_COMMON_MUSIC as UINT,
        CSIDL_COMMON_PICTURES as UINT,
        CSIDL_COMMON_VIDEO as UINT,
    ];
    let mut hr: HRESULT;

    hr = _SHRegisterFolders(
        HKEY_LOCAL_MACHINE,
        core::ptr::null_mut(),
        CPP_COM_WSTR_85531D0A5BB0.as_ptr(),
        CPP_COM_WSTR_D768EFB399CC.as_ptr(),
        FOLDERS.as_ptr(),
        ARRAY_SIZE!(FOLDERS) as UINT,
    );

    return hr;
}
unsafe extern "C" fn set_folder_attributes() -> HRESULT {
    #[derive(Clone, Copy)]
    struct FolderAttrs {
        clsid: *const CLSID,
        wfparsing: u32,
        wfdisplay: u32,
        hideasdel: u32,
        attr: DWORD,
        call_for_attr: DWORD,
    }
    const _: u32 = 1;
    const _: u32 = 1;
    const _: u32 = 1;

    let folders = [
        FolderAttrs {
            clsid: &CLSID_FolderShortcut as *const CLSID,
            wfparsing: (FALSE as u32),
            wfdisplay: (FALSE as u32),
            hideasdel: (FALSE as u32),
            attr: SFGAO_FILESYSTEM | SFGAO_FOLDER | SFGAO_LINK,
            call_for_attr: SFGAO_HASSUBFOLDER | SFGAO_FILESYSTEM | SFGAO_FOLDER | SFGAO_FILESYSANCESTOR,
        },
        FolderAttrs {
            clsid: &CLSID_MyDocuments as *const CLSID,
            wfparsing: (TRUE as u32),
            wfdisplay: (FALSE as u32),
            hideasdel: (FALSE as u32),
            attr: SFGAO_FILESYSANCESTOR | SFGAO_FOLDER | SFGAO_HASSUBFOLDER,
            call_for_attr: SFGAO_FILESYSTEM,
        },
        FolderAttrs {
            clsid: &CLSID_RecycleBin as *const CLSID,
            wfparsing: (FALSE as u32),
            wfdisplay: (FALSE as u32),
            hideasdel: (FALSE as u32),
            attr: SFGAO_FOLDER | SFGAO_DROPTARGET | SFGAO_HASPROPSHEET,
            call_for_attr: 0,
        },
        FolderAttrs {
            clsid: &CLSID_ControlPanel as *const CLSID,
            wfparsing: (FALSE as u32),
            wfdisplay: (TRUE as u32),
            hideasdel: (TRUE as u32),
            attr: SFGAO_FOLDER | SFGAO_HASSUBFOLDER,
            call_for_attr: 0,
        },
        FolderAttrs {
            clsid: &CLSID_Printers as *const CLSID,
            wfparsing: (FALSE as u32),
            wfdisplay: (FALSE as u32),
            hideasdel: (FALSE as u32),
            attr: SFGAO_FOLDER | SFGAO_CANLINK,
            call_for_attr: 0,
        },
    ];

    let mut i: ::core::ffi::c_uint;
    let mut buffer: [WCHAR; 39 + 7 + 13] /* 39 + ARRAY_SIZE(L"CLSID\\") + ARRAY_SIZE(L"\\ShellFolder") */ = core::mem::zeroed();
    let mut res: LONG;
    let mut hkey: HKEY = core::ptr::null_mut();

    i = 0;
    while (i as usize) < folders.len() {
        lstrcpyW( buffer.as_mut_ptr(), CPP_COM_WSTR_6E342AB1A0F1.as_ptr() );
        StringFromGUID2( folders[i as usize].clsid, buffer.as_mut_ptr().offset(lstrlenW(buffer.as_ptr()) as isize), 39 );
        lstrcatW( buffer.as_mut_ptr(), CPP_COM_WSTR_A4F6AF99219B.as_ptr() );
        res = RegCreateKeyExW( HKEY_CLASSES_ROOT, buffer.as_ptr(), 0, core::ptr::null_mut(), 0,
                               KEY_READ | KEY_WRITE, core::ptr::null_mut(), &mut hkey, core::ptr::null_mut());
        if res != 0 {
            return HRESULT_FROM_WIN32((res) as LONG);
        }
        if folders[i as usize].wfparsing != 0 {
            res = RegSetValueExW( hkey, CPP_COM_WSTR_3EE663E8032E.as_ptr(), 0, REG_SZ, CPP_COM_WSTR_96A296D224F2.as_ptr() as *const BYTE, core::mem::size_of::<WCHAR>() as DWORD );
        }
        if folders[i as usize].wfdisplay != 0 {
            res = RegSetValueExW( hkey, CPP_COM_WSTR_8406A3482019.as_ptr(), 0, REG_SZ, CPP_COM_WSTR_96A296D224F2.as_ptr() as *const BYTE, core::mem::size_of::<WCHAR>() as DWORD );
        }
        if folders[i as usize].hideasdel != 0 {
            res = RegSetValueExW( hkey, CPP_COM_WSTR_14FB66B8C8D5.as_ptr(), 0, REG_SZ, CPP_COM_WSTR_96A296D224F2.as_ptr() as *const BYTE, core::mem::size_of::<WCHAR>() as DWORD );
        }
        if folders[i as usize].attr != 0 {
            res = RegSetValueExW( hkey, CPP_COM_WSTR_A38E93E48CB3.as_ptr(), 0, REG_DWORD,
                                  core::ptr::addr_of!(folders[i as usize].attr) as *const BYTE, core::mem::size_of::<DWORD>() as DWORD);
        }
        if folders[i as usize].call_for_attr != 0 {
            res = RegSetValueExW( hkey, CPP_COM_WSTR_0E62386D46C3.as_ptr(), 0, REG_DWORD,
                                 core::ptr::addr_of!(folders[i as usize].call_for_attr) as *const BYTE, core::mem::size_of::<DWORD>() as DWORD);
        }
        RegCloseKey( hkey );
        i = i.wrapping_add(1);
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn SHGetSpecialFolderPathA(
    hwndOwner: HWND,
    szPath: LPSTR,
    nFolder: ::core::ffi::c_int,
    bCreate: BOOL,
) -> BOOL {
    (SHGetFolderPathA(
        hwndOwner,
        nFolder + ((if bCreate != 0 { CSIDL_FLAG_CREATE } else { 0 })) as i32,
        core::ptr::null_mut(),
        0 as DWORD,
        szPath,
    ) == S_OK) as BOOL
}

#[no_mangle]
pub unsafe extern "system" fn SHGetSpecialFolderPathW(
    hwndOwner: HWND,
    szPath: LPWSTR,
    nFolder: ::core::ffi::c_int,
    bCreate: BOOL,
) -> BOOL {
    return (SHGetFolderPathW(
        hwndOwner,
        nFolder
            + ((if bCreate != 0 {
                CSIDL_FLAG_CREATE
            } else {
                0
            })) as i32,
        core::ptr::null_mut(),
        0 as DWORD,
        szPath,
    ) == S_OK) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn SHGetFolderLocationHelper(hwnd: HWND, nFolder: core::ffi::c_int, clsid: REFCLSID, ppidl: *mut LPITEMIDLIST) -> HRESULT {
    let mut hr: HRESULT;
    let mut psf: *mut IShellFolder = core::ptr::null_mut();
    let mut parent: LPITEMIDLIST = core::ptr::null_mut();
    let mut child: LPITEMIDLIST = core::ptr::null_mut();
    *ppidl = core::ptr::null_mut();
    hr = SHGetFolderLocation(hwnd, nFolder, core::ptr::null_mut(), 0, &mut parent);
    if hr < 0 {
        return hr;
    }
    // shellpath.c declares its own 5-argument SHSTDAPI SHBindToObject: the Vista export.
    hr = crate::shell32::utils::SHBindToObject_Export(core::ptr::null_mut(), parent, core::ptr::null_mut(), &raw const IID_IShellFolder as *const _, &mut psf as *mut _ as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        let mut clsidstr: [WCHAR; 2 + 38 + 1] = [0; 2 + 38 + 1];
        clsidstr[0 as usize] = 0x003A as WCHAR;
        clsidstr[1 as usize] = 0x003A as WCHAR;
        StringFromGUID2((clsid).cast(), clsidstr.as_mut_ptr().offset(2 as isize), 38 + 1);
        hr = IShellFolder_ParseDisplayName(psf, hwnd, core::ptr::null_mut(), clsidstr.as_mut_ptr(), core::ptr::null_mut(), &mut child, core::ptr::null_mut());
        if hr >= 0 {
            *ppidl = ILCombine(parent, child);
        }
        IShellFolder_Release(psf);
        ILFree(child);
    }
    ILFree(parent);
    hr
}

#[no_mangle]
pub unsafe extern "system" fn SHGetSpecialFolderPathAW(
    hwndOwner: HWND,
    szPath: LPVOID,
    nFolder: ::core::ffi::c_int,
    bCreate: BOOL,
) -> BOOL {
    if SHELL_OsIsUnicode() != 0 {
        return SHGetSpecialFolderPathW(hwndOwner, szPath as LPWSTR, nFolder, bCreate);
    }
    return SHGetSpecialFolderPathA(hwndOwner, szPath as LPSTR, nFolder, bCreate);
}

#[no_mangle]
pub unsafe extern "system" fn SHGetFolderLocation(
    hwndOwner: HWND,
    nFolder: core::ffi::c_int,
    hToken: HANDLE,
    dwReserved: DWORD,
    ppidl: *mut LPITEMIDLIST,
) -> HRESULT {
    let mut hr: HRESULT = E_INVALIDARG;
    let mut szPath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    if ppidl.is_null() {
        return E_INVALIDARG;
    }
    if dwReserved != 0 {
        return E_INVALIDARG;
    }

    if (nFolder & (CSIDL_FLAG_NO_ALIAS as core::ffi::c_int)) != 0
        && SHGetSpecialFolderPathW(
            hwndOwner,
            szPath.as_mut_ptr(),
            (nFolder & (CSIDL_FOLDER_MASK as core::ffi::c_int)),
            FALSE,
        ) != 0
    {
        *ppidl = ILCreateFromPathW(szPath.as_mut_ptr() as PCWSTR) as LPITEMIDLIST;
        if !(*ppidl).is_null() {
            return S_OK;
        }
    }

    *ppidl = core::ptr::null_mut::<ITEMIDLIST>();
    match (nFolder & (CSIDL_FOLDER_MASK as core::ffi::c_int)) as u32 {
        CSIDL_DESKTOP => {
            *ppidl = _ILCreateDesktop();
        }
        CSIDL_PERSONAL => {
            *ppidl = _ILCreateMyDocuments();
        }
        CSIDL_INTERNET => {
            *ppidl = _ILCreateIExplore();
        }
        CSIDL_CONTROLS => {
            *ppidl = _ILCreateControlPanel();
        }
        CSIDL_PRINTERS => {
            *ppidl = _ILCreatePrinters();
        }
        CSIDL_BITBUCKET => {
            *ppidl = _ILCreateBitBucket();
        }
        CSIDL_DRIVES => {
            *ppidl = _ILCreateMyComputer();
        }
        CSIDL_NETWORK => {
            *ppidl = _ILCreateNetwork();
        }
        CSIDL_CONNECTIONS => {
            hr = SHGetFolderLocationHelper(
                hwndOwner,
                (CSIDL_CONTROLS as i32),
                &raw const CLSID_NetworkConnections as *const _,
                ppidl,
            );
        }
        _ => {
            let mut szPath_0: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

            hr = SHGetFolderPathW(
                hwndOwner,
                nFolder,
                hToken,
                SHGFP_TYPE_CURRENT,
                szPath_0.as_mut_ptr(),
            );
            if hr >= 0 {
                let mut attributes: DWORD = 0;

                hr = SHILCreateFromPathW(
                    szPath_0.as_mut_ptr() as LPCWSTR,
                    ppidl,
                    core::ptr::addr_of_mut!(attributes),
                );
            } else if hr == HRESULT_FROM_WIN32((ERROR_FILE_NOT_FOUND) as LONG) {
                hr = E_FAIL;
            }
        }
    }

    if !(*ppidl).is_null() {
        hr = S_OK;
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn SHGetSpecialFolderLocation(
    hwndOwner: HWND,
    nFolder: core::ffi::c_int,
    ppidl: *mut LPITEMIDLIST,
) -> HRESULT {
    let mut hr: HRESULT = E_INVALIDARG;

    if ppidl.is_null() {
        return E_INVALIDARG;
    }

    hr = SHGetFolderLocation(
        hwndOwner,
        nFolder,
        core::ptr::null_mut(),
        0,
        ppidl,
    );
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn SHGetKnownFolderPath(
    rfid: REFKNOWNFOLDERID,
    mut flags: DWORD,
    token: HANDLE,
    ret_path: *mut *mut WCHAR,
) -> HRESULT {
    let mut pathW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut hr: HRESULT;
    let mut folder: ::core::ffi::c_int = csidl_from_id(rfid);
    let mut shgfp_flags: ::core::ffi::c_int;

    *ret_path = core::ptr::null_mut();

    if folder < 0 {
        return HRESULT_FROM_WIN32((ERROR_FILE_NOT_FOUND as ::core::ffi::c_ulong) as LONG);
    }

    if flags
        & !((KF_FLAG_CREATE as DWORD)
            | (KF_FLAG_SIMPLE_IDLIST as DWORD)
            | (KF_FLAG_DONT_UNEXPAND as DWORD)
            | (KF_FLAG_DONT_VERIFY as DWORD)
            | (KF_FLAG_NO_ALIAS as DWORD)
            | (KF_FLAG_INIT as DWORD)
            | (KF_FLAG_DEFAULT_PATH as DWORD)
            | (KF_FLAG_NOT_PARENT_RELATIVE as DWORD))
        != 0
    {
        return E_INVALIDARG;
    }

    if (flags & ((KF_FLAG_DEFAULT_PATH as DWORD) | (KF_FLAG_NOT_PARENT_RELATIVE as DWORD)))
        == (KF_FLAG_NOT_PARENT_RELATIVE as DWORD)
    {
        return E_INVALIDARG;
    }

    if (flags & (KF_FLAG_NOT_PARENT_RELATIVE as DWORD)) != 0 {
        flags &= !(KF_FLAG_NOT_PARENT_RELATIVE as DWORD);
    }

    folder = (folder as DWORD | (flags & (CSIDL_FLAG_MASK as DWORD))) as ::core::ffi::c_int;
    shgfp_flags = if (flags & (KF_FLAG_DEFAULT_PATH as DWORD)) != 0 {
        SHGFP_TYPE_DEFAULT as ::core::ffi::c_int
    } else {
        SHGFP_TYPE_CURRENT as ::core::ffi::c_int
    };

    hr = SHGetFolderPathAndSubDirW(
        core::ptr::null_mut(),
        folder,
        token,
        shgfp_flags as DWORD,
        core::ptr::null(),
        pathW.as_mut_ptr(),
    );
    if (hr) < 0 {
        return hr;
    }

    *ret_path = CoTaskMemAlloc(
        ((lstrlenW(pathW.as_mut_ptr() as LPCWSTR)
            + (1 as ::core::ffi::c_int)) as SIZE_T)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as *mut WCHAR;
    if (*ret_path).is_null() {
        return E_OUTOFMEMORY;
    }
    lstrcpyW(*ret_path, pathW.as_mut_ptr() as LPCWSTR);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn SHGetFolderPathEx(
    rfid: REFKNOWNFOLDERID,
    flags: DWORD,
    token: HANDLE,
    path: LPWSTR,
    len: DWORD,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut buffer: *mut WCHAR = core::ptr::null_mut();
    if path.is_null() || len == 0 {
        return E_INVALIDARG;
    }
    hr = SHGetKnownFolderPath(rfid, flags, token, core::ptr::addr_of_mut!(buffer));
    if hr >= 0 {
        if ((lstrlenW(buffer as LPCWSTR) + 1) as DWORD) > len {
            CoTaskMemFree(buffer as LPVOID);
            return HRESULT_FROM_WIN32((ERROR_INSUFFICIENT_BUFFER) as LONG);
        }
        lstrcpyW(path, buffer as LPCWSTR);
        CoTaskMemFree(buffer as LPVOID);
    }
    return hr;
}
unsafe extern "C" fn get_known_folder_registry_path(
    rfid: REFKNOWNFOLDERID,
    lpStringGuid: LPWSTR,
    lpPath: *mut LPWSTR,
) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut length: core::ffi::c_int;
    let mut sGuid: [WCHAR; 50] = [0; 50];

    if !rfid.is_null() {
        StringFromGUID2(rfid, sGuid.as_mut_ptr() as LPOLESTR, ARRAY_SIZE!(sGuid) as INT);
    } else {
        lstrcpyW(sGuid.as_mut_ptr(), lpStringGuid);
    }

    length = lstrlenW(CPP_COM_WSTR_6FF0E4FE7B77.as_ptr()) + 51;
    *lpPath = malloc(
        (length as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as LPWSTR;
    if (*lpPath).is_null() {
        hr = E_OUTOFMEMORY;
    }

    if hr >= 0 {
        lstrcpyW(*lpPath, CPP_COM_WSTR_CEB0A5D5C5C2.as_ptr());
        lstrcatW(*lpPath, sGuid.as_mut_ptr());
    }

    hr
}
unsafe extern "C" fn get_known_folder_wstr(regpath: *const WCHAR, value: *const WCHAR, out: *mut *mut WCHAR) -> HRESULT {
    let mut size: DWORD = 0;
    let mut hr: HRESULT;

    size = 0;
    hr = HRESULT_FROM_WIN32((RegGetValueW(HKEY_LOCAL_MACHINE, regpath as LPCWSTR, value as LPCWSTR, RRF_RT_REG_SZ, core::ptr::null_mut(), core::ptr::null_mut(), &raw mut size) as ::core::ffi::c_ulong) as LONG);
    if hr < 0 {
        return hr;
    }

    *out = CoTaskMemAlloc(size as SIZE_T) as *mut WCHAR;
    if (*out).is_null() {
        return E_OUTOFMEMORY;
    }

    hr = HRESULT_FROM_WIN32((RegGetValueW(HKEY_LOCAL_MACHINE, regpath as LPCWSTR, value as LPCWSTR, RRF_RT_REG_SZ, core::ptr::null_mut(), *out as PVOID, &raw mut size) as ::core::ffi::c_ulong) as LONG);
    if hr < 0 {
        CoTaskMemFree(*out as LPVOID);
        *out = core::ptr::null_mut();
    }

    hr
}
unsafe extern "C" fn get_known_folder_dword(registryPath: *const WCHAR, value: *const WCHAR, out: *mut DWORD) -> HRESULT {
    let mut dwSize: DWORD = core::mem::size_of::<DWORD>() as DWORD;
    let mut dwType: DWORD = 0;
    return HRESULT_FROM_WIN32(RegGetValueW(
        HKEY_LOCAL_MACHINE,
        registryPath,
        value,
        RRF_RT_DWORD,
        core::ptr::addr_of_mut!(dwType),
        out as PVOID,
        core::ptr::addr_of_mut!(dwSize),
    ));
}
unsafe extern "C" fn get_known_folder_redirection_place(
    rfid: REFKNOWNFOLDERID,
    rootKey: *mut HKEY,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut lpRegistryPath: LPWSTR = core::ptr::null_mut();
    let mut category: DWORD = core::mem::zeroed();

    hr = get_known_folder_registry_path(rfid, core::ptr::null_mut(), &mut lpRegistryPath);

    if hr >= 0 {
        category = 0;
        hr = get_known_folder_dword(lpRegistryPath, CPP_COM_WSTR_F7F7FC361077.as_ptr(), &mut category);
    }

    if hr >= 0 {
        if category == KF_CATEGORY_COMMON {
            *rootKey = HKEY_LOCAL_MACHINE;
            hr = S_OK;
        } else if category == KF_CATEGORY_PERUSER {
            *rootKey = HKEY_CURRENT_USER;
            hr = S_OK;
        } else {
            hr = E_FAIL;
        }
    }

    free(lpRegistryPath as *mut core::ffi::c_void);
    hr
}
/// The same path, whether or not one of them ends in a backslash.
unsafe fn same_folder(a: LPCWSTR, b: LPCWSTR) -> bool {
    let length = |path: LPCWSTR| {
        let len = lstrlenW(path) as usize;
        if len > 1 && *path.add(len - 1) == b'\\' as u16 { len - 1 } else { len }
    };
    length(a) == length(b) && wcsnicmp(a, b, length(a) as _) == 0
}
unsafe extern "C" fn redirect_known_folder(
    rfid: REFKNOWNFOLDERID,
    hwnd: HWND,
    flags: KF_REDIRECT_FLAGS,
    pszTargetPath: LPCWSTR,
    cFolders: UINT,
    pExclusion: *const KNOWNFOLDERID,
    ppszError: *mut LPWSTR,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut rootKey: HKEY = HKEY_LOCAL_MACHINE;
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut sGuid: [WCHAR; 39] = [0; 39];
    let mut lpRegistryPath: LPWSTR = core::ptr::null_mut();
    let mut lpSrcPath: LPWSTR = core::ptr::null_mut();

    if !ppszError.is_null() {
        *ppszError = core::ptr::null_mut();
    }

    hr = get_known_folder_registry_path(rfid, core::ptr::null_mut(), &mut lpRegistryPath);

    if hr >= 0 {
        hr = get_known_folder_path_by_id(rfid, lpRegistryPath, 0, &mut lpSrcPath);
    }

    free((lpRegistryPath).cast());

    if hr >= 0 {
        hr = get_known_folder_redirection_place(rfid, &mut rootKey);
    }

    if hr >= 0 {
        hr = HRESULT_FROM_WIN32(RegCreateKeyExW(
            rootKey,
            CPP_COM_WSTR_85531D0A5BB0.as_ptr(),
            0,
            core::ptr::null_mut(),
            0,
            KEY_WRITE,
            core::ptr::null_mut(),
            &mut hKey,
            core::ptr::null_mut(),
        ));
    }

    if hr >= 0 {
        StringFromGUID2(rfid, sGuid.as_mut_ptr(), ARRAY_SIZE!(sGuid) as INT);

        hr = HRESULT_FROM_WIN32(RegSetValueExW(
            hKey,
            sGuid.as_ptr(),
            0,
            REG_SZ,
            pszTargetPath as LPBYTE,
            ((lstrlenW(pszTargetPath) + 1) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD,
        ));

        RegCloseKey(hKey);
    }

    SHCreateDirectory(core::ptr::null_mut(), pszTargetPath);

    if hr >= 0 && (flags as UINT & KF_REDIRECT_COPY_CONTENTS as UINT) != 0 {
        let mut srcPath: [WCHAR; (MAX_PATH + 1) as _] =
            [0; (MAX_PATH + 1) as _];
        let mut dstPath: [WCHAR; (MAX_PATH + 1) as _] =
            [0; (MAX_PATH + 1) as _];
        let mut fileOp: SHFILEOPSTRUCTW = core::mem::zeroed();

        ZeroMemory(
            srcPath.as_mut_ptr() as *mut core::ffi::c_void,
            core::mem::size_of_val(&srcPath),
        );
        lstrcpyW(srcPath.as_mut_ptr(), lpSrcPath);
        lstrcatW(srcPath.as_mut_ptr(), CPP_COM_WSTR_91C9DC2992DB.as_ptr());

        ZeroMemory(
            dstPath.as_mut_ptr() as *mut core::ffi::c_void,
            core::mem::size_of_val(&dstPath),
        );
        lstrcpyW(dstPath.as_mut_ptr(), pszTargetPath);

        ZeroMemory(
            &mut fileOp as *mut SHFILEOPSTRUCTW as *mut core::ffi::c_void,
            core::mem::size_of::<SHFILEOPSTRUCTW>(),
        );

        if (flags as UINT & KF_REDIRECT_DEL_SOURCE_CONTENTS as UINT) != 0 {
            fileOp.wFunc = FO_MOVE as UINT;
        } else {
            fileOp.wFunc = FO_COPY as UINT;
        }

        fileOp.pFrom = srcPath.as_mut_ptr();
        fileOp.pTo = dstPath.as_mut_ptr();
        fileOp.fFlags = FOF_NO_UI as FILEOP_FLAGS;

        hr = if SHFileOperationW(&mut fileOp) == 0 {
            S_OK
        } else {
            E_FAIL
        };

        if (flags as UINT & KF_REDIRECT_DEL_SOURCE_CONTENTS as UINT) != 0 {
            // The move drops the result of each single file, so only the folder itself tells whether
            // everything arrived. The C deletes it with all that was left behind, even if it's the
            // target itself.
            if same_folder(lpSrcPath, pszTargetPath) {
                hr = S_OK;
            } else if PathIsDirectoryEmptyW(lpSrcPath) == 0 || crate::shell32::shlfileop::Win32RemoveDirectoryW(lpSrcPath) == 0 {
                hr = E_FAIL;
            }
        }
    }

    CoTaskMemFree(lpSrcPath as LPVOID);

    return hr;
}
unsafe extern "C" fn impl_from_IKnownFolder(iface: *mut IKnownFolder) -> *mut knownfolder {
    (iface as *mut u8).sub(core::mem::offset_of!(knownfolder, IKnownFolder_iface)) as *mut knownfolder
}
unsafe extern "system" fn knownfolder_AddRef(iface: *mut IKnownFolder) -> ULONG {
    let knownfolder: *mut knownfolder = impl_from_IKnownFolder(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*knownfolder).refs)) as ULONG;
}
unsafe extern "system" fn knownfolder_Release(iface: *mut IKnownFolder) -> ULONG {
    let knownfolder: *mut knownfolder = impl_from_IKnownFolder(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*knownfolder).refs));
    if refs == 0 {
        free((*knownfolder).registryPath as *mut core::ffi::c_void);
        free(knownfolder as *mut core::ffi::c_void);
    }
    refs as ULONG
}

unsafe extern "system" fn knownfolder_QueryInterface(
    iface: *mut IKnownFolder,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This = impl_from_IKnownFolder(iface);

    *ppv = core::ptr::null_mut();
    if IsEqualGUID(riid, &IID_IKnownFolder) != false || IsEqualGUID(riid, &IID_IUnknown) != false {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(riid, &IID_IMarshal) != false {
        return E_NOINTERFACE;
    } else {
        return E_NOINTERFACE;
    }
    IKnownFolder_AddRef(iface);
    return S_OK;
}
unsafe extern "C" fn knownfolder_set_id(
    knownfolder: *mut knownfolder,
    kfid: *const KNOWNFOLDERID,
) -> HRESULT {
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut hr: HRESULT;

    (*knownfolder).id = *kfid;

    hr = get_known_folder_registry_path(
        kfid,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!((*knownfolder).registryPath),
    );
    if hr >= 0 {
        hr = HRESULT_FROM_WIN32((RegOpenKeyExW(
            HKEY_LOCAL_MACHINE as HKEY,
            (*knownfolder).registryPath as LPCWSTR,
            0 as DWORD,
            KEY_ENUMERATE_SUB_KEYS as REGSAM,
            core::ptr::addr_of_mut!(hKey),
        ) as ::core::ffi::c_ulong) as LONG);
    }

    if hr >= 0 {
        hr = S_OK;
        RegCloseKey(hKey);
    } else {
        free((*knownfolder).registryPath as *mut ::core::ffi::c_void);
        (*knownfolder).registryPath = core::ptr::null_mut();
        hr = S_OK;
    }

    hr
}

unsafe extern "system" fn knownfolder_GetId(iface: *mut IKnownFolder, pkfid: *mut KNOWNFOLDERID) -> HRESULT {
    let knownfolder: *mut knownfolder = impl_from_IKnownFolder(iface);
    *pkfid = (*knownfolder).id;
    return S_OK;
}

unsafe extern "system" fn knownfolder_GetCategory(
    iface: *mut IKnownFolder,
    pCategory: *mut KF_CATEGORY,
) -> HRESULT {
    let knownfolder: *mut knownfolder = impl_from_IKnownFolder(iface);
    let mut hr: HRESULT = S_OK;

    if (*knownfolder).registryPath.is_null() {
        hr = E_FAIL;
    }

    if hr >= 0 {
        hr = get_known_folder_dword(
            (*knownfolder).registryPath as *const WCHAR,
            CPP_COM_WSTR_F7F7FC361077.as_ptr(),
            pCategory as *mut DWORD,
        );
    }

    hr
}

unsafe extern "system" fn knownfolder_GetShellItem(
    iface: *mut IKnownFolder,
    flags: DWORD,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let knownfolder: *mut knownfolder = impl_from_IKnownFolder(iface);
    return SHGetKnownFolderItem(
        core::ptr::addr_of_mut!((*knownfolder).id),
        flags as KNOWN_FOLDER_FLAG,
        core::ptr::null_mut(),
        riid,
        ppv,
    );
}
unsafe extern "C" fn get_known_folder_path(
    sFolderId: LPWSTR,
    registryPath: LPWSTR,
    ppszPath: *mut LPWSTR,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut dwSize: DWORD;
    let mut dwType: DWORD = 0;
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut parentGuid: [WCHAR; 39] = [0; 39];
    let mut category: DWORD = 0;
    let mut parentRegistryPath: LPWSTR = core::ptr::null_mut();
    let mut parentPath: LPWSTR = core::ptr::null_mut();
    let mut hRedirectionRootKey: HKEY = core::ptr::null_mut();

    TRACE!("(%s, %p)\n", debugstr_w(registryPath as *const WCHAR), ppszPath);

    *ppszPath = core::ptr::null_mut();

    /* check if folder has parent */
    dwSize = core::mem::size_of::<[WCHAR; 39]>() as DWORD;
    hr = HRESULT_FROM_WIN32((RegGetValueW(
        HKEY_LOCAL_MACHINE,
        registryPath as LPCWSTR,
        CPP_COM_WSTR_A3CFA861971B.as_ptr() as LPCWSTR,
        RRF_RT_REG_SZ,
        core::ptr::addr_of_mut!(dwType),
        parentGuid.as_mut_ptr() as PVOID,
        core::ptr::addr_of_mut!(dwSize),
    ) as ::core::ffi::c_ulong) as LONG);
    if hr == HRESULT_FROM_WIN32((ERROR_FILE_NOT_FOUND) as LONG) {
        hr = S_FALSE;
    }

    if hr == S_OK {
        /* get parent's known folder path (recursive) */
        hr = get_known_folder_registry_path(
            core::ptr::null(),
            parentGuid.as_mut_ptr() as LPWSTR,
            core::ptr::addr_of_mut!(parentRegistryPath),
        );
        if hr < 0 {
            return hr;
        }

        hr = get_known_folder_path(
            parentGuid.as_mut_ptr() as LPWSTR,
            parentRegistryPath,
            core::ptr::addr_of_mut!(parentPath),
        );
        if hr < 0 {
            free(parentRegistryPath as *mut ::core::ffi::c_void);
            return hr;
        }

        lstrcatW(path.as_mut_ptr() as LPWSTR, parentPath as LPCWSTR);
        lstrcatW(path.as_mut_ptr() as LPWSTR, CPP_COM_WSTR_B7FC02907B1F.as_ptr() as LPCWSTR);

        free(parentRegistryPath as *mut ::core::ffi::c_void);
        free(parentPath as *mut ::core::ffi::c_void);
    }

    /* check, if folder was redirected */
    if hr >= 0 {
        hr = get_known_folder_dword(
            registryPath as *const WCHAR,
            CPP_COM_WSTR_F7F7FC361077.as_ptr() as *const WCHAR,
            core::ptr::addr_of_mut!(category),
        );
    }

    if hr >= 0 {
        if category == KF_CATEGORY_COMMON {
            hRedirectionRootKey = HKEY_LOCAL_MACHINE;
        } else if category == KF_CATEGORY_PERUSER {
            hRedirectionRootKey = HKEY_CURRENT_USER;
        }

        if !hRedirectionRootKey.is_null() {
            hr = HRESULT_FROM_WIN32((RegGetValueW(
                hRedirectionRootKey,
                CPP_COM_WSTR_85531D0A5BB0.as_ptr() as LPCWSTR,
                sFolderId as LPCWSTR,
                RRF_RT_REG_SZ,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(dwSize),
            ) as ::core::ffi::c_ulong) as LONG);

            if hr >= 0 {
                *ppszPath = CoTaskMemAlloc(
                    (dwSize as SIZE_T).wrapping_add(
                        ((lstrlenW(path.as_ptr() as LPCWSTR)
                            + 1) as SIZE_T)
                            .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
                    ),
                ) as LPWSTR;
                if (*ppszPath).is_null() {
                    hr = E_OUTOFMEMORY;
                }
            }

            if hr >= 0 {
                lstrcpyW(*ppszPath, path.as_ptr() as LPCWSTR);
                hr = HRESULT_FROM_WIN32((RegGetValueW(
                    hRedirectionRootKey,
                    CPP_COM_WSTR_85531D0A5BB0.as_ptr() as LPCWSTR,
                    sFolderId as LPCWSTR,
                    RRF_RT_REG_SZ,
                    core::ptr::null_mut(),
                    (*ppszPath).offset(lstrlenW(path.as_ptr() as LPCWSTR) as isize)
                        as PVOID,
                    core::ptr::addr_of_mut!(dwSize),
                ) as ::core::ffi::c_ulong) as LONG);
            }
        }

        if (*ppszPath).is_null() {
            /* no redirection, use previous way - read the relative path from folder definition */
            hr = HRESULT_FROM_WIN32((RegGetValueW(
                HKEY_LOCAL_MACHINE,
                registryPath as LPCWSTR,
                CPP_COM_WSTR_59510E79AF41.as_ptr() as LPCWSTR,
                RRF_RT_REG_SZ,
                core::ptr::addr_of_mut!(dwType),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(dwSize),
            ) as ::core::ffi::c_ulong) as LONG);

            if hr >= 0 {
                *ppszPath = CoTaskMemAlloc(
                    (dwSize as SIZE_T).wrapping_add(
                        ((lstrlenW(path.as_ptr() as LPCWSTR)
                            + 1) as SIZE_T)
                            .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
                    ),
                ) as LPWSTR;
                if (*ppszPath).is_null() {
                    hr = E_OUTOFMEMORY;
                }
            }

            if hr >= 0 {
                lstrcpyW(*ppszPath, path.as_ptr() as LPCWSTR);
                hr = HRESULT_FROM_WIN32((RegGetValueW(
                    HKEY_LOCAL_MACHINE,
                    registryPath as LPCWSTR,
                    CPP_COM_WSTR_59510E79AF41.as_ptr() as LPCWSTR,
                    RRF_RT_REG_SZ,
                    core::ptr::addr_of_mut!(dwType),
                    (*ppszPath).offset(lstrlenW(path.as_ptr() as LPCWSTR) as isize)
                        as PVOID,
                    core::ptr::addr_of_mut!(dwSize),
                ) as ::core::ffi::c_ulong) as LONG);
            }
        }
    }

    TRACE!("returning path: %s\n", debugstr_w(*ppszPath as *const WCHAR));

    hr
}
unsafe extern "C" fn get_known_folder_path_by_id(
    folderId: REFKNOWNFOLDERID,
    lpRegistryPath: LPWSTR,
    dwFlags: DWORD,
    ppszPath: *mut LPWSTR,
) -> HRESULT {
    let mut hr: HRESULT = E_FAIL;
    let mut sGuid: [WCHAR; 39] = [0; 39];
    let mut dwAttributes: DWORD;

    if !lpRegistryPath.is_null() {
        StringFromGUID2(folderId, sGuid.as_mut_ptr(), ARRAY_SIZE!(sGuid) as INT);

        hr = get_known_folder_path(sGuid.as_mut_ptr(), lpRegistryPath, ppszPath);
    }

    if hr < 0 {
        hr = SHGetKnownFolderPath(folderId, dwFlags, core::ptr::null_mut(), ppszPath as *mut *mut WCHAR);
    }

    if hr < 0 {
        return hr;
    }

    dwAttributes = GetFileAttributesW(*ppszPath as LPCWSTR);
    if dwAttributes == INVALID_FILE_ATTRIBUTES || (dwAttributes & FILE_ATTRIBUTE_DIRECTORY) == 0 {
        CoTaskMemFree(*ppszPath as LPVOID);
        *ppszPath = core::ptr::null_mut();
        hr = HRESULT_FROM_WIN32((ERROR_FILE_NOT_FOUND) as LONG);
    }

    hr
}

unsafe extern "system" fn knownfolder_GetPath(
    iface: *mut IKnownFolder,
    dwFlags: DWORD,
    ppszPath: *mut LPWSTR,
) -> HRESULT {
    let knownfolder: *mut knownfolder = impl_from_IKnownFolder(iface);

    return get_known_folder_path_by_id(
        core::ptr::addr_of_mut!((*knownfolder).id),
        (*knownfolder).registryPath,
        dwFlags,
        ppszPath,
    );
}
unsafe extern "system" fn knownfolder_SetPath(
    iface: *mut IKnownFolder,
    dwFlags: DWORD,
    pszPath: LPCWSTR,
) -> HRESULT {
    let knownfolder: *mut knownfolder = impl_from_IKnownFolder(iface);
    let mut hr: HRESULT = S_OK;

    if (*knownfolder).registryPath.is_null() {
        hr = E_FAIL;
    }

    if hr >= 0 {
        hr = redirect_known_folder(
            core::ptr::addr_of_mut!((*knownfolder).id),
            core::ptr::null_mut(),
            0 as KF_REDIRECT_FLAGS,
            pszPath,
            0 as UINT,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
    }

    hr
}

unsafe extern "system" fn knownfolder_GetIDList(
    iface: *mut IKnownFolder,
    flags: DWORD,
    ppidl: *mut PIDLIST_ABSOLUTE,
) -> HRESULT {
    let knownfolder: *mut knownfolder = impl_from_IKnownFolder(iface);
    return SHGetKnownFolderIDList(
        core::ptr::addr_of_mut!((*knownfolder).id),
        flags,
        core::ptr::null_mut(),
        ppidl,
    );
}
unsafe extern "system" fn knownfolder_GetFolderType(
    iface: *mut IKnownFolder,
    pftid: *mut FOLDERTYPEID,
) -> HRESULT {
    // FIXME("%p\n", pftid);
    E_NOTIMPL
}

unsafe extern "system" fn knownfolder_GetRedirectionCapabilities(
    iface: *mut IKnownFolder,
    pCapabilities: *mut KF_REDIRECTION_CAPABILITIES,
) -> HRESULT {
    if pCapabilities.is_null() {
        return E_INVALIDARG;
    }
    *pCapabilities = KF_REDIRECTION_CAPABILITIES_DENY_ALL;
    return S_OK;
}
unsafe extern "system" fn knownfolder_GetFolderDefinition(
    iface: *mut IKnownFolder,
    pKFD: *mut KNOWNFOLDER_DEFINITION,
) -> HRESULT {
    let knownfolder: *mut knownfolder = impl_from_IKnownFolder(iface);
    let mut hr: HRESULT;
    let mut dwSize: DWORD;
    let mut parentGuid: [WCHAR; 39] = [0; 39];

    if pKFD.is_null() {
        return E_INVALIDARG;
    }

    ZeroMemory(pKFD as *mut core::ffi::c_void, core::mem::size_of::<KNOWNFOLDER_DEFINITION>());

    hr = get_known_folder_dword(
        (*knownfolder).registryPath as *const WCHAR,
        CPP_COM_WSTR_F7F7FC361077.as_ptr(),
        &raw mut (*pKFD).category as *mut DWORD,
    );
    if hr < 0 {
        return hr;
    }

    hr = get_known_folder_wstr(
        (*knownfolder).registryPath as *const WCHAR,
        CPP_COM_WSTR_76E480513E2C.as_ptr(),
        &raw mut (*pKFD).pszName,
    );
    if hr < 0 {
        return hr;
    }

    dwSize = core::mem::size_of::<[WCHAR; 39]>() as DWORD;
    hr = HRESULT_FROM_WIN32(RegGetValueW(
        HKEY_LOCAL_MACHINE,
        (*knownfolder).registryPath as LPCWSTR,
        CPP_COM_WSTR_A3CFA861971B.as_ptr(),
        RRF_RT_REG_SZ,
        core::ptr::null_mut::<DWORD>(),
        &raw mut parentGuid as *mut WCHAR as PVOID,
        &raw mut dwSize,
    ));
    if hr >= 0 {
        hr = IIDFromString(
            &raw mut parentGuid as *mut WCHAR as LPCOLESTR,
            &raw mut (*pKFD).fidParent,
        );
        if hr < 0 {
            return hr;
        }
    }

    get_known_folder_dword(
        (*knownfolder).registryPath as *const WCHAR,
        CPP_COM_WSTR_A38E93E48CB3.as_ptr(),
        &raw mut (*pKFD).dwAttributes,
    );

    get_known_folder_wstr(
        (*knownfolder).registryPath as *const WCHAR,
        CPP_COM_WSTR_59510E79AF41.as_ptr(),
        &raw mut (*pKFD).pszRelativePath,
    );

    get_known_folder_wstr(
        (*knownfolder).registryPath as *const WCHAR,
        CPP_COM_WSTR_98EFE60258BE.as_ptr(),
        &raw mut (*pKFD).pszParsingName,
    );

    return S_OK;
}
unsafe extern "C" fn knownfolder_create(knownfolder: *mut *mut knownfolder) -> HRESULT {
    let mut kf: *mut knownfolder = core::ptr::null_mut();

    kf = malloc(core::mem::size_of::<knownfolder>() as size_t) as *mut knownfolder;
    if kf.is_null() {
        return E_OUTOFMEMORY;
    }

    (*kf).IKnownFolder_iface.lpVtbl = core::ptr::addr_of!(knownfolder_vtbl) as *mut _;
    (*kf).refs = 1 as LONG;
    memset(
        core::ptr::addr_of_mut!((*kf).id) as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<KNOWNFOLDERID>() as size_t,
    );
    (*kf).registryPath = core::ptr::null_mut();

    *knownfolder = kf;

    return S_OK;
}
unsafe extern "C" fn impl_from_IKnownFolderManager(iface: *mut IKnownFolderManager) -> *mut foldermanager {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(foldermanager, IKnownFolderManager_iface)) as *mut foldermanager
}

unsafe extern "system" fn foldermanager_AddRef(iface: *mut IKnownFolderManager) -> ULONG {
    let foldermanager: *mut foldermanager = impl_from_IKnownFolderManager(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*foldermanager).refs)) as ULONG;
}

unsafe extern "system" fn foldermanager_Release(iface: *mut IKnownFolderManager) -> ULONG {
    let foldermanager: *mut foldermanager = impl_from_IKnownFolderManager(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*foldermanager).refs);
    if refs == 0 {
        free((*foldermanager).ids as *mut ::core::ffi::c_void);
        free(foldermanager as *mut ::core::ffi::c_void);
    }
    refs as ULONG
}

unsafe extern "system" fn foldermanager_QueryInterface(
    iface: *mut IKnownFolderManager,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut foldermanager = impl_from_IKnownFolderManager(iface);
    *ppv = core::ptr::null_mut();
    if IsEqualGUID(riid, &IID_IKnownFolderManager) != false || IsEqualGUID(riid, &IID_IUnknown) != false {
        *ppv = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(riid, &IID_IMarshal) != false {
        return E_NOINTERFACE;
    } else {
        return E_NOINTERFACE;
    }
    IKnownFolderManager_AddRef(iface);
    return S_OK;
}
unsafe extern "system" fn foldermanager_FolderIdFromCsidl(
    iface: *mut IKnownFolderManager,
    nCsidl: core::ffi::c_int,
    pfid: *mut KNOWNFOLDERID,
) -> HRESULT {
    if nCsidl >= ARRAY_SIZE!(CSIDL_Data) as core::ffi::c_int {
        return E_INVALIDARG;
    }
    *pfid = *CSIDL_Data[nCsidl as usize].id;
    return S_OK;
}
unsafe extern "system" fn foldermanager_FolderIdToCsidl(
    iface: *mut IKnownFolderManager,
    rfid: REFKNOWNFOLDERID,
    pnCsidl: *mut core::ffi::c_int,
) -> HRESULT {
    let mut csidl: core::ffi::c_int = 0;
    csidl = csidl_from_id(rfid);
    if csidl == -1 {
        return E_INVALIDARG;
    }
    *pnCsidl = csidl;
    S_OK
}
unsafe extern "system" fn foldermanager_GetFolderIds(
    iface: *mut IKnownFolderManager,
    ppKFId: *mut *mut KNOWNFOLDERID,
    pCount: *mut UINT,
) -> HRESULT {
    let fm: *mut foldermanager = impl_from_IKnownFolderManager(iface);

    *ppKFId = CoTaskMemAlloc(
        ((*fm).num_ids as SIZE_T).wrapping_mul(::core::mem::size_of::<KNOWNFOLDERID>() as SIZE_T),
    ) as *mut KNOWNFOLDERID;
    memcpy(
        *ppKFId as *mut ::core::ffi::c_void,
        (*fm).ids as *const ::core::ffi::c_void,
        ((*fm).num_ids as usize).wrapping_mul(::core::mem::size_of::<KNOWNFOLDERID>() as usize),
    );
    *pCount = (*fm).num_ids;
    return S_OK;
}
unsafe extern "C" fn is_knownfolder(fm: *mut foldermanager, id: *const KNOWNFOLDERID) -> BOOL {
    let mut i: UINT;
    let mut hr: HRESULT;
    let mut registryPath: LPWSTR = core::ptr::null_mut();
    let mut hKey: HKEY = core::ptr::null_mut();

    i = 0;
    while i < (*fm).num_ids {
        if IsEqualGUID((*fm).ids.add(i as usize) as *const GUID, id as *const GUID) != false {
            return TRUE;
        }
        i += 1;
    }

    hr = get_known_folder_registry_path(id, core::ptr::null_mut(), &mut registryPath);
    if hr >= 0 {
        hr = HRESULT_FROM_WIN32(RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            registryPath as LPCWSTR,
            0,
            KEY_ENUMERATE_SUB_KEYS,
            &mut hKey,
        ));
        free(registryPath as *mut core::ffi::c_void);
    }

    if hr >= 0 {
        hr = S_OK;
        RegCloseKey(hKey);
    }

    (hr == S_OK) as BOOL
}

unsafe extern "system" fn foldermanager_GetFolder(
    iface: *mut IKnownFolderManager,
    rfid: REFKNOWNFOLDERID,
    ppkf: *mut *mut IKnownFolder,
) -> HRESULT {
    let fm: *mut foldermanager = impl_from_IKnownFolderManager(iface);
    let mut kf: *mut knownfolder = core::ptr::null_mut();
    let mut hr: HRESULT;

    if is_knownfolder(fm, rfid) == 0 {
        return E_INVALIDARG;
    }
    hr = knownfolder_create(&raw mut kf);
    if hr >= 0 {
        hr = knownfolder_set_id(kf, rfid);
        *ppkf = &raw mut (*kf).IKnownFolder_iface;
    } else {
        *ppkf = core::ptr::null_mut();
    }

    hr
}

unsafe extern "system" fn foldermanager_GetFolderByName(
    iface: *mut IKnownFolderManager,
    pszCanonicalName: LPCWSTR,
    ppkf: *mut *mut IKnownFolder,
) -> HRESULT {
    let fm: *mut foldermanager = impl_from_IKnownFolderManager(iface);
    let mut kf: *mut knownfolder = core::ptr::null_mut();
    let mut found: BOOL = FALSE;
    let mut hr: HRESULT;
    let mut i: UINT;

    i = 0;
    while i < (*fm).num_ids {
        let mut path: *mut WCHAR = core::ptr::null_mut();
        let mut name: *mut WCHAR = core::ptr::null_mut();
        hr = get_known_folder_registry_path((*fm).ids.offset(i as isize) as *mut KNOWNFOLDERID, core::ptr::null_mut(), &mut path);
        if hr < 0 {
            return hr;
        }

        hr = get_known_folder_wstr(path, CPP_COM_WSTR_76E480513E2C.as_ptr(), &mut name);
        free(path as *mut core::ffi::c_void);
        if hr < 0 {
            return hr;
        }

        found = (wcsicmp(pszCanonicalName as *const WCHAR, name) == 0) as BOOL;
        CoTaskMemFree(name as LPVOID);
        if found != 0 {
            break;
        }
        i = i.wrapping_add(1);
    }

    if found != 0 {
        hr = knownfolder_create(&mut kf);
        if hr < 0 {
            return hr;
        }

        hr = knownfolder_set_id(kf, (*fm).ids.offset(i as isize) as *mut KNOWNFOLDERID);
        if hr < 0 {
            IKnownFolder_Release(&mut (*kf).IKnownFolder_iface);
            return hr;
        }
        *ppkf = &mut (*kf).IKnownFolder_iface;
    } else {
        hr = HRESULT_FROM_WIN32((ERROR_FILE_NOT_FOUND) as LONG);
        *ppkf = core::ptr::null_mut();
    }

    hr
}
unsafe extern "C" fn register_folder(rfid: *const KNOWNFOLDERID, pKFD: *const KNOWNFOLDER_DEFINITION) -> HRESULT {
    let mut hr: HRESULT;
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut dwDisp: DWORD = 0;
    let mut registryPath: LPWSTR = core::ptr::null_mut();

    hr = get_known_folder_registry_path(rfid, core::ptr::null_mut(), &raw mut registryPath);

    if hr >= 0 {
        hr = HRESULT_FROM_WIN32((RegCreateKeyExW(
            HKEY_LOCAL_MACHINE,
            registryPath as LPCWSTR,
            0,
            core::ptr::null_mut(),
            0,
            KEY_WRITE,
            core::ptr::null_mut(),
            &raw mut hKey,
            &raw mut dwDisp,
        ) as ::core::ffi::c_ulong) as LONG);
    }

    if hr >= 0 {
        hr = HRESULT_FROM_WIN32((RegSetValueExW(
            hKey,
            CPP_COM_WSTR_F7F7FC361077.as_ptr(),
            0,
            REG_DWORD,
            core::ptr::addr_of!((*pKFD).category) as LPBYTE,
            core::mem::size_of::<KF_CATEGORY>() as DWORD,
        ) as ::core::ffi::c_ulong) as LONG);

        if hr >= 0 && (*pKFD).dwAttributes != 0 {
            hr = HRESULT_FROM_WIN32((RegSetValueExW(
                hKey,
                CPP_COM_WSTR_A38E93E48CB3.as_ptr(),
                0,
                REG_DWORD,
                core::ptr::addr_of!((*pKFD).dwAttributes) as LPBYTE,
                core::mem::size_of::<DWORD>() as DWORD,
            ) as ::core::ffi::c_ulong) as LONG);
        }

        if hr >= 0 {
            hr = HRESULT_FROM_WIN32((RegSetValueExW(
                hKey,
                CPP_COM_WSTR_76E480513E2C.as_ptr(),
                0,
                REG_SZ,
                (*pKFD).pszName as LPBYTE as *const BYTE,
                (((lstrlenW((*pKFD).pszName as LPCWSTR) + 1) as usize)
                    * core::mem::size_of::<WCHAR>()) as DWORD,
            ) as ::core::ffi::c_ulong) as LONG);
        }

        if hr >= 0 && !(*pKFD).pszParsingName.is_null() {
            hr = HRESULT_FROM_WIN32((RegSetValueExW(
                hKey,
                CPP_COM_WSTR_98EFE60258BE.as_ptr(),
                0,
                REG_SZ,
                (*pKFD).pszParsingName as LPBYTE as *const BYTE,
                (((lstrlenW((*pKFD).pszParsingName as LPCWSTR) + 1) as usize)
                    * core::mem::size_of::<WCHAR>()) as DWORD,
            ) as ::core::ffi::c_ulong) as LONG);
        }

        if hr >= 0
            && !IsEqualGUID(
                core::ptr::addr_of!((*pKFD).fidParent),
                core::ptr::addr_of!(GUID_NULL),
            )
        {
            let mut sParentGuid: [WCHAR; 39] = [0; 39];
            StringFromGUID2(
                core::ptr::addr_of!((*pKFD).fidParent),
                sParentGuid.as_mut_ptr(),
                ARRAY_SIZE!(sParentGuid) as INT,
            );

            /* this known folder has parent folder */
            hr = HRESULT_FROM_WIN32((RegSetValueExW(
                hKey,
                CPP_COM_WSTR_A3CFA861971B.as_ptr(),
                0,
                REG_SZ,
                sParentGuid.as_mut_ptr() as LPBYTE as *const BYTE,
                core::mem::size_of_val(&sParentGuid) as DWORD,
            ) as ::core::ffi::c_ulong) as LONG);
        }

        if hr >= 0
            && (*pKFD).category != KF_CATEGORY_VIRTUAL
            && !(*pKFD).pszRelativePath.is_null()
        {
            hr = HRESULT_FROM_WIN32((RegSetValueExW(
                hKey,
                CPP_COM_WSTR_59510E79AF41.as_ptr(),
                0,
                REG_SZ,
                (*pKFD).pszRelativePath as LPBYTE as *const BYTE,
                (((lstrlenW((*pKFD).pszRelativePath as LPCWSTR) + 1) as usize)
                    * core::mem::size_of::<WCHAR>()) as DWORD,
            ) as ::core::ffi::c_ulong) as LONG);
        }

        RegCloseKey(hKey);

        if hr < 0 {
            SHDeleteKeyW(HKEY_LOCAL_MACHINE, registryPath as LPCWSTR);
        }
    }

    free(registryPath as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "system" fn foldermanager_RegisterFolder(
    iface: *mut IKnownFolderManager,
    rfid: REFKNOWNFOLDERID,
    pKFD: *const KNOWNFOLDER_DEFINITION,
) -> HRESULT {
    register_folder(rfid, pKFD)
}

unsafe extern "system" fn foldermanager_UnregisterFolder(
    iface: *mut IKnownFolderManager,
    rfid: REFKNOWNFOLDERID,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut registryPath: LPWSTR = core::ptr::null_mut::<WCHAR>();

    hr = get_known_folder_registry_path(rfid, core::ptr::null_mut::<WCHAR>(), &raw mut registryPath);

    if hr >= 0 {
        hr = HRESULT_FROM_WIN32((SHDeleteKeyW(
            HKEY_LOCAL_MACHINE as HKEY,
            registryPath as LPCWSTR,
        )) as LONG);
    }

    free(registryPath as *mut core::ffi::c_void);
    let _ = iface;
    hr
}
unsafe extern "system" fn foldermanager_FindFolderFromPath(
    iface: *mut IKnownFolderManager,
    pszPath: LPCWSTR,
    mode: FFFP_MODE,
    ppkf: *mut *mut IKnownFolder,
) -> HRESULT {
    // FIXME("%s, 0x%08x, %p\n", debugstr_w(pszPath), mode, ppkf);
    E_NOTIMPL
}
unsafe extern "system" fn foldermanager_FindFolderFromIDList(
    iface: *mut IKnownFolderManager,
    pidl: PCIDLIST_ABSOLUTE,
    ppkf: *mut *mut IKnownFolder,
) -> HRESULT {
    // FIXME("%p, %p\n", pidl, ppkf);
    E_NOTIMPL
}

unsafe extern "system" fn foldermanager_Redirect(
    iface: *mut IKnownFolderManager,
    rfid: REFKNOWNFOLDERID,
    hwnd: HWND,
    flags: KF_REDIRECT_FLAGS,
    pszTargetPath: LPCWSTR,
    cFolders: UINT,
    pExclusion: *const KNOWNFOLDERID,
    ppszError: *mut LPWSTR,
) -> HRESULT {
    return redirect_known_folder(rfid, hwnd, flags, pszTargetPath, cFolders, pExclusion, ppszError);
}
unsafe extern "C" fn foldermanager_create(ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut i: UINT;
    let mut j: UINT;
    let fm: *mut foldermanager = malloc(core::mem::size_of::<foldermanager>() as size_t) as *mut foldermanager;
    if fm.is_null() {
        return E_OUTOFMEMORY;
    }

    (*fm).IKnownFolderManager_iface.lpVtbl = &raw const foldermanager_vtbl;
    (*fm).refs = 1;
    (*fm).num_ids = 0;

    i = 0;
    while (i as usize) < CSIDL_Data.len() {
        if !IsEqualGUID(CSIDL_Data[i as usize].id, &GUID_NULL) {
            (*fm).num_ids += 1;
        }
        i += 1;
    }

    (*fm).ids = malloc(((*fm).num_ids as size_t) * core::mem::size_of::<KNOWNFOLDERID>() as size_t) as *mut KNOWNFOLDERID;
    if (*fm).ids.is_null() {
        free(fm as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    j = 0;
    i = j;
    while (i as usize) < CSIDL_Data.len() {
        if !IsEqualGUID(CSIDL_Data[i as usize].id, &GUID_NULL) {
            *(*fm).ids.add(j as usize) = *CSIDL_Data[i as usize].id;
            j += 1;
        }
        i += 1;
    }

    *ppv = core::ptr::addr_of_mut!((*fm).IKnownFolderManager_iface) as *mut core::ffi::c_void;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn KnownFolderManager_Constructor(punk: *mut IUnknown, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let _ = riid;
    if ppv.is_null() {
        return E_POINTER;
    }
    if !punk.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    return foldermanager_create(ppv);
}

#[no_mangle]
pub unsafe extern "system" fn SHGetKnownFolderIDList(
    rfid: REFKNOWNFOLDERID,
    mut flags: DWORD,
    mut token: HANDLE,
    mut pidl: *mut PIDLIST_ABSOLUTE,
) -> HRESULT {
    if pidl.is_null() {
        return E_INVALIDARG;
    }

    *pidl = core::ptr::null_mut::<ITEMIDLIST_ABSOLUTE>();
    if IsEqualIID(rfid, &raw const FOLDERID_Desktop) {
        *pidl = _ILCreateDesktop() as PIDLIST_ABSOLUTE;
    } else if IsEqualIID(rfid, &raw const FOLDERID_RecycleBinFolder) {
        *pidl = _ILCreateBitBucket() as PIDLIST_ABSOLUTE;
    } else if IsEqualIID(rfid, &raw const FOLDERID_ComputerFolder) {
        *pidl = _ILCreateMyComputer() as PIDLIST_ABSOLUTE;
    } else if IsEqualIID(rfid, &raw const FOLDERID_PrintersFolder) {
        *pidl = _ILCreatePrinters() as PIDLIST_ABSOLUTE;
    } else if IsEqualIID(rfid, &raw const FOLDERID_ControlPanelFolder) {
        *pidl = _ILCreateControlPanel() as PIDLIST_ABSOLUTE;
    } else if IsEqualIID(rfid, &raw const FOLDERID_NetworkFolder) {
        *pidl = _ILCreateNetwork() as PIDLIST_ABSOLUTE;
    } else if IsEqualIID(rfid, &raw const FOLDERID_Documents) {
        *pidl = _ILCreateMyDocuments() as PIDLIST_ABSOLUTE;
    } else {
        let mut attributes: DWORD = 0;
        let mut pathW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut hr: HRESULT = 0;

        hr = SHGetKnownFolderPath(rfid, flags, token, &raw mut pathW);
        if hr < 0 {
            return hr;
        }

        hr = SHILCreateFromPathW(pathW as LPCWSTR, pidl as *mut LPITEMIDLIST, &raw mut attributes);
        CoTaskMemFree(pathW as LPVOID);
        return hr;
    }

    return if !(*pidl).is_null() {
        S_OK
    } else {
        E_FAIL
    };
}

#[no_mangle]
pub unsafe extern "system" fn SHGetKnownFolderItem(
    rfid: REFKNOWNFOLDERID,
    flags: KNOWN_FOLDER_FLAG,
    hToken: HANDLE,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut pidl: PIDLIST_ABSOLUTE = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = SHGetKnownFolderIDList(rfid, flags as DWORD, hToken, &mut pidl);
    if hr < 0 {
        *ppv = core::ptr::null_mut();
        return hr;
    }

    hr = SHCreateItemFromIDList(pidl as PCIDLIST_ABSOLUTE, (riid).cast(), ppv);
    CoTaskMemFree(pidl as LPVOID);
    hr
}
unsafe extern "C" fn register_system_knownfolders() {
    let mut i: core::ffi::c_int = 0;
    while (i as usize) < (ARRAY_SIZE!(CSIDL_Data) as usize) {
        let folder: *const CSIDL_DATA = &raw const CSIDL_Data[i as usize];
        if !(*folder).name.is_null() {
            let mut kfd: KNOWNFOLDER_DEFINITION = core::mem::zeroed();
            kfd.category = (*folder).category;
            kfd.pszName = (*folder).name as *mut WCHAR;
            kfd.pszDescription = core::ptr::null_mut();
            kfd.fidParent = if !(*folder).parent.is_null() {
                *(*folder).parent
            } else {
                GUID_NULL
            };
            kfd.pszRelativePath = (*folder).path as *mut WCHAR;
            kfd.pszParsingName = (*folder).parsing as *mut WCHAR;
            kfd.pszTooltip = core::ptr::null_mut();
            kfd.pszLocalizedName = core::ptr::null_mut();
            kfd.pszIcon = core::ptr::null_mut();
            kfd.pszSecurity = core::ptr::null_mut();
            kfd.dwAttributes = (*folder).attributes;
            kfd.kfdFlags = (*folder).flags;
            kfd.ftidType = if !(*folder).typeid.is_null() {
                *(*folder).typeid
            } else {
                GUID_NULL
            };
            register_folder((*folder).id, &raw mut kfd);
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn SHELL_RegisterShellFolders() -> HRESULT {
    let mut hr: HRESULT;
    hr = _SHRegisterUserShellFolders(TRUE);
    if hr >= 0 {
        hr = _SHRegisterUserShellFolders(FALSE);
    }
    if hr >= 0 {
        hr = _SHRegisterCommonShellFolders();
    }
    if hr >= 0 {
        hr = set_folder_attributes();
    }
    if hr >= 0 {
        register_system_knownfolders();
    }
    hr
}

// COM vtable tables — generated from shellpath.c by vtbl_gen.py
/// shellpath.c:1662 `static const IApplicationDestinationsVtbl ApplicationDestinationsVtbl`  (slot order: c-header:shobjidl.h)
pub static ApplicationDestinationsVtbl: IApplicationDestinationsVtbl = IApplicationDestinationsVtbl {
    QueryInterface: ApplicationDestinations_QueryInterface,
    AddRef: ApplicationDestinations_AddRef,
    Release: ApplicationDestinations_Release,
    SetAppID: ApplicationDestinations_SetAppID,
    RemoveDestination: ApplicationDestinations_RemoveDestination,
    RemoveAllDestinations: ApplicationDestinations_RemoveAllDestinations,
};

/// shellpath.c:1775 `static const IApplicationDocumentListsVtbl ApplicationDocumentListsVtbl`  (slot order: c-header:shobjidl.h)
pub static ApplicationDocumentListsVtbl: IApplicationDocumentListsVtbl = IApplicationDocumentListsVtbl {
    QueryInterface: ApplicationDocumentLists_QueryInterface,
    AddRef: ApplicationDocumentLists_AddRef,
    Release: ApplicationDocumentLists_Release,
    SetAppID: ApplicationDocumentLists_SetAppID,
    GetList: ApplicationDocumentLists_GetList,
};

/// shellpath.c:5244 `static const IKnownFolderVtbl knownfolder_vtbl`  (slot order: c-header:shobjidl.h)
pub static knownfolder_vtbl: IKnownFolderVtbl = IKnownFolderVtbl {
    QueryInterface: knownfolder_QueryInterface,
    AddRef: knownfolder_AddRef,
    Release: knownfolder_Release,
    GetId: knownfolder_GetId,
    GetCategory: knownfolder_GetCategory,
    GetShellItem: knownfolder_GetShellItem,
    GetPath: knownfolder_GetPath,
    SetPath: knownfolder_SetPath,
    GetIDList: knownfolder_GetIDList,
    GetFolderType: knownfolder_GetFolderType,
    GetRedirectionCapabilities: knownfolder_GetRedirectionCapabilities,
    GetFolderDefinition: knownfolder_GetFolderDefinition,
};

/// shellpath.c:5595 `static const IKnownFolderManagerVtbl foldermanager_vtbl`  (slot order: c-header:shobjidl.h)
pub static foldermanager_vtbl: IKnownFolderManagerVtbl = IKnownFolderManagerVtbl {
    QueryInterface: foldermanager_QueryInterface,
    AddRef: foldermanager_AddRef,
    Release: foldermanager_Release,
    FolderIdFromCsidl: foldermanager_FolderIdFromCsidl,
    FolderIdToCsidl: foldermanager_FolderIdToCsidl,
    GetFolderIds: foldermanager_GetFolderIds,
    GetFolder: foldermanager_GetFolder,
    GetFolderByName: foldermanager_GetFolderByName,
    RegisterFolder: foldermanager_RegisterFolder,
    UnregisterFolder: foldermanager_UnregisterFolder,
    FindFolderFromPath: foldermanager_FindFolderFromPath,
    FindFolderFromIDList: foldermanager_FindFolderFromIDList,
    Redirect: foldermanager_Redirect,
};
