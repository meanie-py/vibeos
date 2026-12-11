/* advpack is Rust (sdk/lib/rust/advpack-rust); a CMake target needs one TU. */
typedef int advpack_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char advpack_export_anchor_0 __asm__("_AddDelBackupEntryA@16");
extern char advpack_export_anchor_1 __asm__("_AddDelBackupEntryW@16");
extern char advpack_export_anchor_2 __asm__("_AdvInstallFileA@28");
extern char advpack_export_anchor_3 __asm__("_AdvInstallFileW@28");
extern char advpack_export_anchor_4 __asm__("_CloseINFEngine@4");
extern char advpack_export_anchor_5 __asm__("_DelNodeA@8");
extern char advpack_export_anchor_6 __asm__("_DelNodeRunDLL32A@16");
extern char advpack_export_anchor_7 __asm__("_DelNodeRunDLL32W@16");
extern char advpack_export_anchor_8 __asm__("_DelNodeW@8");
extern char advpack_export_anchor_9 __asm__("_DoInfInstall@4");
extern char advpack_export_anchor_10 __asm__("_ExecuteCabA@12");
extern char advpack_export_anchor_11 __asm__("_ExecuteCabW@12");
extern char advpack_export_anchor_12 __asm__("_ExtractFilesA@24");
extern char advpack_export_anchor_13 __asm__("_ExtractFilesW@24");
extern char advpack_export_anchor_14 __asm__("_FileSaveMarkNotExistA@12");
extern char advpack_export_anchor_15 __asm__("_FileSaveMarkNotExistW@12");
extern char advpack_export_anchor_16 __asm__("_FileSaveRestoreA@20");
extern char advpack_export_anchor_17 __asm__("_FileSaveRestoreOnINFA@28");
extern char advpack_export_anchor_18 __asm__("_FileSaveRestoreOnINFW@28");
extern char advpack_export_anchor_19 __asm__("_FileSaveRestoreW@20");
extern char advpack_export_anchor_20 __asm__("_GetVersionFromFileA@16");
extern char advpack_export_anchor_21 __asm__("_GetVersionFromFileExA@16");
extern char advpack_export_anchor_22 __asm__("_GetVersionFromFileExW@16");
extern char advpack_export_anchor_23 __asm__("_GetVersionFromFileW@16");
extern char advpack_export_anchor_24 __asm__("_IsNTAdmin@8");
extern char advpack_export_anchor_25 __asm__("_LaunchINFSectionA@16");
extern char advpack_export_anchor_26 __asm__("_LaunchINFSectionExA@16");
extern char advpack_export_anchor_27 __asm__("_LaunchINFSectionExW@16");
extern char advpack_export_anchor_28 __asm__("_LaunchINFSectionW@16");
extern char advpack_export_anchor_29 __asm__("_NeedReboot@4");
extern char advpack_export_anchor_30 __asm__("_NeedRebootInit@0");
extern char advpack_export_anchor_31 __asm__("_OpenINFEngineA@20");
extern char advpack_export_anchor_32 __asm__("_OpenINFEngineW@20");
extern char advpack_export_anchor_33 __asm__("_RebootCheckOnInstallA@16");
extern char advpack_export_anchor_34 __asm__("_RebootCheckOnInstallW@16");
extern char advpack_export_anchor_35 __asm__("_RegInstallA@12");
extern char advpack_export_anchor_36 __asm__("_RegInstallW@12");
extern char advpack_export_anchor_37 __asm__("_RegRestoreAllA@12");
extern char advpack_export_anchor_38 __asm__("_RegRestoreAllW@12");
extern char advpack_export_anchor_39 __asm__("_RegSaveRestoreA@28");
extern char advpack_export_anchor_40 __asm__("_RegSaveRestoreOnINFA@28");
extern char advpack_export_anchor_41 __asm__("_RegSaveRestoreOnINFW@28");
extern char advpack_export_anchor_42 __asm__("_RegSaveRestoreW@28");
extern char advpack_export_anchor_43 __asm__("_RegisterOCX@16");
extern char advpack_export_anchor_44 __asm__("_RunSetupCommandA@32");
extern char advpack_export_anchor_45 __asm__("_RunSetupCommandW@32");
extern char advpack_export_anchor_46 __asm__("_SetPerUserSecValuesA@4");
extern char advpack_export_anchor_47 __asm__("_SetPerUserSecValuesW@4");
extern char advpack_export_anchor_48 __asm__("_TranslateInfStringA@32");
extern char advpack_export_anchor_49 __asm__("_TranslateInfStringExA@32");
extern char advpack_export_anchor_50 __asm__("_TranslateInfStringExW@32");
extern char advpack_export_anchor_51 __asm__("_TranslateInfStringW@32");
extern char advpack_export_anchor_52 __asm__("_UserInstStubWrapperA@16");
extern char advpack_export_anchor_53 __asm__("_UserInstStubWrapperW@16");
extern char advpack_export_anchor_54 __asm__("_UserUnInstStubWrapperA@16");
extern char advpack_export_anchor_55 __asm__("_UserUnInstStubWrapperW@16");
__attribute__((used)) static const void *const advpack_export_anchors[] = {
    &advpack_export_anchor_0,
    &advpack_export_anchor_1,
    &advpack_export_anchor_2,
    &advpack_export_anchor_3,
    &advpack_export_anchor_4,
    &advpack_export_anchor_5,
    &advpack_export_anchor_6,
    &advpack_export_anchor_7,
    &advpack_export_anchor_8,
    &advpack_export_anchor_9,
    &advpack_export_anchor_10,
    &advpack_export_anchor_11,
    &advpack_export_anchor_12,
    &advpack_export_anchor_13,
    &advpack_export_anchor_14,
    &advpack_export_anchor_15,
    &advpack_export_anchor_16,
    &advpack_export_anchor_17,
    &advpack_export_anchor_18,
    &advpack_export_anchor_19,
    &advpack_export_anchor_20,
    &advpack_export_anchor_21,
    &advpack_export_anchor_22,
    &advpack_export_anchor_23,
    &advpack_export_anchor_24,
    &advpack_export_anchor_25,
    &advpack_export_anchor_26,
    &advpack_export_anchor_27,
    &advpack_export_anchor_28,
    &advpack_export_anchor_29,
    &advpack_export_anchor_30,
    &advpack_export_anchor_31,
    &advpack_export_anchor_32,
    &advpack_export_anchor_33,
    &advpack_export_anchor_34,
    &advpack_export_anchor_35,
    &advpack_export_anchor_36,
    &advpack_export_anchor_37,
    &advpack_export_anchor_38,
    &advpack_export_anchor_39,
    &advpack_export_anchor_40,
    &advpack_export_anchor_41,
    &advpack_export_anchor_42,
    &advpack_export_anchor_43,
    &advpack_export_anchor_44,
    &advpack_export_anchor_45,
    &advpack_export_anchor_46,
    &advpack_export_anchor_47,
    &advpack_export_anchor_48,
    &advpack_export_anchor_49,
    &advpack_export_anchor_50,
    &advpack_export_anchor_51,
    &advpack_export_anchor_52,
    &advpack_export_anchor_53,
    &advpack_export_anchor_54,
    &advpack_export_anchor_55,
    0,
};
#elif defined(__x86_64__)
extern char advpack_export_anchor_0 __asm__("AddDelBackupEntryA");
extern char advpack_export_anchor_1 __asm__("AddDelBackupEntryW");
extern char advpack_export_anchor_2 __asm__("AdvInstallFileA");
extern char advpack_export_anchor_3 __asm__("AdvInstallFileW");
extern char advpack_export_anchor_4 __asm__("CloseINFEngine");
extern char advpack_export_anchor_5 __asm__("DelNodeA");
extern char advpack_export_anchor_6 __asm__("DelNodeRunDLL32A");
extern char advpack_export_anchor_7 __asm__("DelNodeRunDLL32W");
extern char advpack_export_anchor_8 __asm__("DelNodeW");
extern char advpack_export_anchor_9 __asm__("DoInfInstall");
extern char advpack_export_anchor_10 __asm__("ExecuteCabA");
extern char advpack_export_anchor_11 __asm__("ExecuteCabW");
extern char advpack_export_anchor_12 __asm__("ExtractFilesA");
extern char advpack_export_anchor_13 __asm__("ExtractFilesW");
extern char advpack_export_anchor_14 __asm__("FileSaveMarkNotExistA");
extern char advpack_export_anchor_15 __asm__("FileSaveMarkNotExistW");
extern char advpack_export_anchor_16 __asm__("FileSaveRestoreA");
extern char advpack_export_anchor_17 __asm__("FileSaveRestoreOnINFA");
extern char advpack_export_anchor_18 __asm__("FileSaveRestoreOnINFW");
extern char advpack_export_anchor_19 __asm__("FileSaveRestoreW");
extern char advpack_export_anchor_20 __asm__("GetVersionFromFileA");
extern char advpack_export_anchor_21 __asm__("GetVersionFromFileExA");
extern char advpack_export_anchor_22 __asm__("GetVersionFromFileExW");
extern char advpack_export_anchor_23 __asm__("GetVersionFromFileW");
extern char advpack_export_anchor_24 __asm__("IsNTAdmin");
extern char advpack_export_anchor_25 __asm__("LaunchINFSectionA");
extern char advpack_export_anchor_26 __asm__("LaunchINFSectionExA");
extern char advpack_export_anchor_27 __asm__("LaunchINFSectionExW");
extern char advpack_export_anchor_28 __asm__("LaunchINFSectionW");
extern char advpack_export_anchor_29 __asm__("NeedReboot");
extern char advpack_export_anchor_30 __asm__("NeedRebootInit");
extern char advpack_export_anchor_31 __asm__("OpenINFEngineA");
extern char advpack_export_anchor_32 __asm__("OpenINFEngineW");
extern char advpack_export_anchor_33 __asm__("RebootCheckOnInstallA");
extern char advpack_export_anchor_34 __asm__("RebootCheckOnInstallW");
extern char advpack_export_anchor_35 __asm__("RegInstallA");
extern char advpack_export_anchor_36 __asm__("RegInstallW");
extern char advpack_export_anchor_37 __asm__("RegRestoreAllA");
extern char advpack_export_anchor_38 __asm__("RegRestoreAllW");
extern char advpack_export_anchor_39 __asm__("RegSaveRestoreA");
extern char advpack_export_anchor_40 __asm__("RegSaveRestoreOnINFA");
extern char advpack_export_anchor_41 __asm__("RegSaveRestoreOnINFW");
extern char advpack_export_anchor_42 __asm__("RegSaveRestoreW");
extern char advpack_export_anchor_43 __asm__("RegisterOCX");
extern char advpack_export_anchor_44 __asm__("RunSetupCommandA");
extern char advpack_export_anchor_45 __asm__("RunSetupCommandW");
extern char advpack_export_anchor_46 __asm__("SetPerUserSecValuesA");
extern char advpack_export_anchor_47 __asm__("SetPerUserSecValuesW");
extern char advpack_export_anchor_48 __asm__("TranslateInfStringA");
extern char advpack_export_anchor_49 __asm__("TranslateInfStringExA");
extern char advpack_export_anchor_50 __asm__("TranslateInfStringExW");
extern char advpack_export_anchor_51 __asm__("TranslateInfStringW");
extern char advpack_export_anchor_52 __asm__("UserInstStubWrapperA");
extern char advpack_export_anchor_53 __asm__("UserInstStubWrapperW");
extern char advpack_export_anchor_54 __asm__("UserUnInstStubWrapperA");
extern char advpack_export_anchor_55 __asm__("UserUnInstStubWrapperW");
__attribute__((used)) static const void *const advpack_export_anchors[] = {
    &advpack_export_anchor_0,
    &advpack_export_anchor_1,
    &advpack_export_anchor_2,
    &advpack_export_anchor_3,
    &advpack_export_anchor_4,
    &advpack_export_anchor_5,
    &advpack_export_anchor_6,
    &advpack_export_anchor_7,
    &advpack_export_anchor_8,
    &advpack_export_anchor_9,
    &advpack_export_anchor_10,
    &advpack_export_anchor_11,
    &advpack_export_anchor_12,
    &advpack_export_anchor_13,
    &advpack_export_anchor_14,
    &advpack_export_anchor_15,
    &advpack_export_anchor_16,
    &advpack_export_anchor_17,
    &advpack_export_anchor_18,
    &advpack_export_anchor_19,
    &advpack_export_anchor_20,
    &advpack_export_anchor_21,
    &advpack_export_anchor_22,
    &advpack_export_anchor_23,
    &advpack_export_anchor_24,
    &advpack_export_anchor_25,
    &advpack_export_anchor_26,
    &advpack_export_anchor_27,
    &advpack_export_anchor_28,
    &advpack_export_anchor_29,
    &advpack_export_anchor_30,
    &advpack_export_anchor_31,
    &advpack_export_anchor_32,
    &advpack_export_anchor_33,
    &advpack_export_anchor_34,
    &advpack_export_anchor_35,
    &advpack_export_anchor_36,
    &advpack_export_anchor_37,
    &advpack_export_anchor_38,
    &advpack_export_anchor_39,
    &advpack_export_anchor_40,
    &advpack_export_anchor_41,
    &advpack_export_anchor_42,
    &advpack_export_anchor_43,
    &advpack_export_anchor_44,
    &advpack_export_anchor_45,
    &advpack_export_anchor_46,
    &advpack_export_anchor_47,
    &advpack_export_anchor_48,
    &advpack_export_anchor_49,
    &advpack_export_anchor_50,
    &advpack_export_anchor_51,
    &advpack_export_anchor_52,
    &advpack_export_anchor_53,
    &advpack_export_anchor_54,
    &advpack_export_anchor_55,
    0,
};
#elif defined(__aarch64__)
extern char advpack_export_anchor_0 __asm__("AddDelBackupEntryA");
extern char advpack_export_anchor_1 __asm__("AddDelBackupEntryW");
extern char advpack_export_anchor_2 __asm__("AdvInstallFileA");
extern char advpack_export_anchor_3 __asm__("AdvInstallFileW");
extern char advpack_export_anchor_4 __asm__("CloseINFEngine");
extern char advpack_export_anchor_5 __asm__("DelNodeA");
extern char advpack_export_anchor_6 __asm__("DelNodeRunDLL32A");
extern char advpack_export_anchor_7 __asm__("DelNodeRunDLL32W");
extern char advpack_export_anchor_8 __asm__("DelNodeW");
extern char advpack_export_anchor_9 __asm__("DoInfInstall");
extern char advpack_export_anchor_10 __asm__("ExecuteCabA");
extern char advpack_export_anchor_11 __asm__("ExecuteCabW");
extern char advpack_export_anchor_12 __asm__("ExtractFilesA");
extern char advpack_export_anchor_13 __asm__("ExtractFilesW");
extern char advpack_export_anchor_14 __asm__("FileSaveMarkNotExistA");
extern char advpack_export_anchor_15 __asm__("FileSaveMarkNotExistW");
extern char advpack_export_anchor_16 __asm__("FileSaveRestoreA");
extern char advpack_export_anchor_17 __asm__("FileSaveRestoreOnINFA");
extern char advpack_export_anchor_18 __asm__("FileSaveRestoreOnINFW");
extern char advpack_export_anchor_19 __asm__("FileSaveRestoreW");
extern char advpack_export_anchor_20 __asm__("GetVersionFromFileA");
extern char advpack_export_anchor_21 __asm__("GetVersionFromFileExA");
extern char advpack_export_anchor_22 __asm__("GetVersionFromFileExW");
extern char advpack_export_anchor_23 __asm__("GetVersionFromFileW");
extern char advpack_export_anchor_24 __asm__("IsNTAdmin");
extern char advpack_export_anchor_25 __asm__("LaunchINFSectionA");
extern char advpack_export_anchor_26 __asm__("LaunchINFSectionExA");
extern char advpack_export_anchor_27 __asm__("LaunchINFSectionExW");
extern char advpack_export_anchor_28 __asm__("LaunchINFSectionW");
extern char advpack_export_anchor_29 __asm__("NeedReboot");
extern char advpack_export_anchor_30 __asm__("NeedRebootInit");
extern char advpack_export_anchor_31 __asm__("OpenINFEngineA");
extern char advpack_export_anchor_32 __asm__("OpenINFEngineW");
extern char advpack_export_anchor_33 __asm__("RebootCheckOnInstallA");
extern char advpack_export_anchor_34 __asm__("RebootCheckOnInstallW");
extern char advpack_export_anchor_35 __asm__("RegInstallA");
extern char advpack_export_anchor_36 __asm__("RegInstallW");
extern char advpack_export_anchor_37 __asm__("RegRestoreAllA");
extern char advpack_export_anchor_38 __asm__("RegRestoreAllW");
extern char advpack_export_anchor_39 __asm__("RegSaveRestoreA");
extern char advpack_export_anchor_40 __asm__("RegSaveRestoreOnINFA");
extern char advpack_export_anchor_41 __asm__("RegSaveRestoreOnINFW");
extern char advpack_export_anchor_42 __asm__("RegSaveRestoreW");
extern char advpack_export_anchor_43 __asm__("RegisterOCX");
extern char advpack_export_anchor_44 __asm__("RunSetupCommandA");
extern char advpack_export_anchor_45 __asm__("RunSetupCommandW");
extern char advpack_export_anchor_46 __asm__("SetPerUserSecValuesA");
extern char advpack_export_anchor_47 __asm__("SetPerUserSecValuesW");
extern char advpack_export_anchor_48 __asm__("TranslateInfStringA");
extern char advpack_export_anchor_49 __asm__("TranslateInfStringExA");
extern char advpack_export_anchor_50 __asm__("TranslateInfStringExW");
extern char advpack_export_anchor_51 __asm__("TranslateInfStringW");
extern char advpack_export_anchor_52 __asm__("UserInstStubWrapperA");
extern char advpack_export_anchor_53 __asm__("UserInstStubWrapperW");
extern char advpack_export_anchor_54 __asm__("UserUnInstStubWrapperA");
extern char advpack_export_anchor_55 __asm__("UserUnInstStubWrapperW");
__attribute__((used)) static const void *const advpack_export_anchors[] = {
    &advpack_export_anchor_0,
    &advpack_export_anchor_1,
    &advpack_export_anchor_2,
    &advpack_export_anchor_3,
    &advpack_export_anchor_4,
    &advpack_export_anchor_5,
    &advpack_export_anchor_6,
    &advpack_export_anchor_7,
    &advpack_export_anchor_8,
    &advpack_export_anchor_9,
    &advpack_export_anchor_10,
    &advpack_export_anchor_11,
    &advpack_export_anchor_12,
    &advpack_export_anchor_13,
    &advpack_export_anchor_14,
    &advpack_export_anchor_15,
    &advpack_export_anchor_16,
    &advpack_export_anchor_17,
    &advpack_export_anchor_18,
    &advpack_export_anchor_19,
    &advpack_export_anchor_20,
    &advpack_export_anchor_21,
    &advpack_export_anchor_22,
    &advpack_export_anchor_23,
    &advpack_export_anchor_24,
    &advpack_export_anchor_25,
    &advpack_export_anchor_26,
    &advpack_export_anchor_27,
    &advpack_export_anchor_28,
    &advpack_export_anchor_29,
    &advpack_export_anchor_30,
    &advpack_export_anchor_31,
    &advpack_export_anchor_32,
    &advpack_export_anchor_33,
    &advpack_export_anchor_34,
    &advpack_export_anchor_35,
    &advpack_export_anchor_36,
    &advpack_export_anchor_37,
    &advpack_export_anchor_38,
    &advpack_export_anchor_39,
    &advpack_export_anchor_40,
    &advpack_export_anchor_41,
    &advpack_export_anchor_42,
    &advpack_export_anchor_43,
    &advpack_export_anchor_44,
    &advpack_export_anchor_45,
    &advpack_export_anchor_46,
    &advpack_export_anchor_47,
    &advpack_export_anchor_48,
    &advpack_export_anchor_49,
    &advpack_export_anchor_50,
    &advpack_export_anchor_51,
    &advpack_export_anchor_52,
    &advpack_export_anchor_53,
    &advpack_export_anchor_54,
    &advpack_export_anchor_55,
    0,
};
#endif
