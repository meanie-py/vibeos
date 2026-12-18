/* mscoree is Rust (sdk/lib/rust/mscoree-rust); a CMake target needs one TU. */
typedef int mscoree_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char mscoree_export_anchor_0 __asm__("_CLRCreateInstance@12");
extern char mscoree_export_anchor_1 __asm__("_ClrCreateManagedInstance@12");
extern char mscoree_export_anchor_2 __asm__("_CoEEShutDownCOM@0");
extern char mscoree_export_anchor_3 __asm__("_CoInitializeCor@4");
extern char mscoree_export_anchor_4 __asm__("_CorBindToCurrentRuntime@16");
extern char mscoree_export_anchor_5 __asm__("_CorBindToRuntimeEx@24");
extern char mscoree_export_anchor_6 __asm__("_CorBindToRuntimeHost@32");
extern char mscoree_export_anchor_7 __asm__("_CorExitProcess@4");
extern char mscoree_export_anchor_8 __asm__("_CorGetSvc@4");
extern char mscoree_export_anchor_9 __asm__("_CorIsLatestSvc@8");
extern char mscoree_export_anchor_10 __asm__("_CreateConfigStream@8");
extern char mscoree_export_anchor_11 __asm__("_CreateDebuggingInterfaceFromVersion@12");
extern char mscoree_export_anchor_12 __asm__("_CreateInterface@12");
extern char mscoree_export_anchor_13 __asm__("_DllCanUnloadNow@0");
extern char mscoree_export_anchor_14 __asm__("_DllGetClassObject@12");
extern char mscoree_export_anchor_15 __asm__("_DllRegisterServer@0");
extern char mscoree_export_anchor_16 __asm__("_DllUnregisterServer@0");
extern char mscoree_export_anchor_17 __asm__("_GetAssemblyMDImport@12");
extern char mscoree_export_anchor_18 __asm__("_GetCORSystemDirectory@12");
extern char mscoree_export_anchor_19 __asm__("_GetCORVersion@12");
extern char mscoree_export_anchor_20 __asm__("_GetFileVersion@16");
extern char mscoree_export_anchor_21 __asm__("_GetRealProcAddress@8");
extern char mscoree_export_anchor_22 __asm__("_GetRequestedRuntimeInfo@44");
extern char mscoree_export_anchor_23 __asm__("_GetRequestedRuntimeVersion@16");
extern char mscoree_export_anchor_24 __asm__("_GetTokenForVTableEntry@8");
extern char mscoree_export_anchor_25 __asm__("_GetVersionFromProcess@16");
extern char mscoree_export_anchor_26 __asm__("_LoadLibraryShim@16");
extern char mscoree_export_anchor_27 __asm__("_LoadStringRC@16");
extern char mscoree_export_anchor_28 __asm__("_LoadStringRCEx@24");
extern char mscoree_export_anchor_29 __asm__("_LockClrVersion@12");
extern char mscoree_export_anchor_30 __asm__("_ND_CopyObjDst@16");
extern char mscoree_export_anchor_31 __asm__("_ND_CopyObjSrc@16");
extern char mscoree_export_anchor_32 __asm__("_ND_RI2@8");
extern char mscoree_export_anchor_33 __asm__("_ND_RI4@8");
extern char mscoree_export_anchor_34 __asm__("_ND_RI8@8");
extern char mscoree_export_anchor_35 __asm__("_ND_RU1@8");
extern char mscoree_export_anchor_36 __asm__("_ND_WI2@12");
extern char mscoree_export_anchor_37 __asm__("_ND_WI4@12");
extern char mscoree_export_anchor_38 __asm__("_ND_WI8@16");
extern char mscoree_export_anchor_39 __asm__("_ND_WU1@12");
extern char mscoree_export_anchor_40 __asm__("_StrongNameSignatureVerification@12");
extern char mscoree_export_anchor_41 __asm__("_StrongNameSignatureVerificationEx@12");
extern char mscoree_export_anchor_42 __asm__("_StrongNameTokenFromAssembly@12");
extern char mscoree_export_anchor_43 __asm__("__CorDllMain@12");
extern char mscoree_export_anchor_44 __asm__("__CorExeMain2@20");
extern char mscoree_export_anchor_45 __asm__("__CorExeMain@0");
extern char mscoree_export_anchor_46 __asm__("__CorImageUnloading@4");
extern char mscoree_export_anchor_47 __asm__("__CorValidateImage@8");
__attribute__((used)) static const void *const mscoree_export_anchors[] = {
    &mscoree_export_anchor_0,
    &mscoree_export_anchor_1,
    &mscoree_export_anchor_2,
    &mscoree_export_anchor_3,
    &mscoree_export_anchor_4,
    &mscoree_export_anchor_5,
    &mscoree_export_anchor_6,
    &mscoree_export_anchor_7,
    &mscoree_export_anchor_8,
    &mscoree_export_anchor_9,
    &mscoree_export_anchor_10,
    &mscoree_export_anchor_11,
    &mscoree_export_anchor_12,
    &mscoree_export_anchor_13,
    &mscoree_export_anchor_14,
    &mscoree_export_anchor_15,
    &mscoree_export_anchor_16,
    &mscoree_export_anchor_17,
    &mscoree_export_anchor_18,
    &mscoree_export_anchor_19,
    &mscoree_export_anchor_20,
    &mscoree_export_anchor_21,
    &mscoree_export_anchor_22,
    &mscoree_export_anchor_23,
    &mscoree_export_anchor_24,
    &mscoree_export_anchor_25,
    &mscoree_export_anchor_26,
    &mscoree_export_anchor_27,
    &mscoree_export_anchor_28,
    &mscoree_export_anchor_29,
    &mscoree_export_anchor_30,
    &mscoree_export_anchor_31,
    &mscoree_export_anchor_32,
    &mscoree_export_anchor_33,
    &mscoree_export_anchor_34,
    &mscoree_export_anchor_35,
    &mscoree_export_anchor_36,
    &mscoree_export_anchor_37,
    &mscoree_export_anchor_38,
    &mscoree_export_anchor_39,
    &mscoree_export_anchor_40,
    &mscoree_export_anchor_41,
    &mscoree_export_anchor_42,
    &mscoree_export_anchor_43,
    &mscoree_export_anchor_44,
    &mscoree_export_anchor_45,
    &mscoree_export_anchor_46,
    &mscoree_export_anchor_47,
    0,
};
#elif defined(__x86_64__)
extern char mscoree_export_anchor_0 __asm__("CLRCreateInstance");
extern char mscoree_export_anchor_1 __asm__("ClrCreateManagedInstance");
extern char mscoree_export_anchor_2 __asm__("CoEEShutDownCOM");
extern char mscoree_export_anchor_3 __asm__("CoInitializeCor");
extern char mscoree_export_anchor_4 __asm__("CorBindToCurrentRuntime");
extern char mscoree_export_anchor_5 __asm__("CorBindToRuntimeEx");
extern char mscoree_export_anchor_6 __asm__("CorBindToRuntimeHost");
extern char mscoree_export_anchor_7 __asm__("CorExitProcess");
extern char mscoree_export_anchor_8 __asm__("CorGetSvc");
extern char mscoree_export_anchor_9 __asm__("CorIsLatestSvc");
extern char mscoree_export_anchor_10 __asm__("CreateConfigStream");
extern char mscoree_export_anchor_11 __asm__("CreateDebuggingInterfaceFromVersion");
extern char mscoree_export_anchor_12 __asm__("CreateInterface");
extern char mscoree_export_anchor_13 __asm__("DllCanUnloadNow");
extern char mscoree_export_anchor_14 __asm__("DllGetClassObject");
extern char mscoree_export_anchor_15 __asm__("DllRegisterServer");
extern char mscoree_export_anchor_16 __asm__("DllUnregisterServer");
extern char mscoree_export_anchor_17 __asm__("GetAssemblyMDImport");
extern char mscoree_export_anchor_18 __asm__("GetCORSystemDirectory");
extern char mscoree_export_anchor_19 __asm__("GetCORVersion");
extern char mscoree_export_anchor_20 __asm__("GetFileVersion");
extern char mscoree_export_anchor_21 __asm__("GetRealProcAddress");
extern char mscoree_export_anchor_22 __asm__("GetRequestedRuntimeInfo");
extern char mscoree_export_anchor_23 __asm__("GetRequestedRuntimeVersion");
extern char mscoree_export_anchor_24 __asm__("GetTokenForVTableEntry");
extern char mscoree_export_anchor_25 __asm__("GetVersionFromProcess");
extern char mscoree_export_anchor_26 __asm__("LoadLibraryShim");
extern char mscoree_export_anchor_27 __asm__("LoadStringRC");
extern char mscoree_export_anchor_28 __asm__("LoadStringRCEx");
extern char mscoree_export_anchor_29 __asm__("LockClrVersion");
extern char mscoree_export_anchor_30 __asm__("ND_CopyObjDst");
extern char mscoree_export_anchor_31 __asm__("ND_CopyObjSrc");
extern char mscoree_export_anchor_32 __asm__("ND_RI2");
extern char mscoree_export_anchor_33 __asm__("ND_RI4");
extern char mscoree_export_anchor_34 __asm__("ND_RI8");
extern char mscoree_export_anchor_35 __asm__("ND_RU1");
extern char mscoree_export_anchor_36 __asm__("ND_WI2");
extern char mscoree_export_anchor_37 __asm__("ND_WI4");
extern char mscoree_export_anchor_38 __asm__("ND_WI8");
extern char mscoree_export_anchor_39 __asm__("ND_WU1");
extern char mscoree_export_anchor_40 __asm__("StrongNameSignatureVerification");
extern char mscoree_export_anchor_41 __asm__("StrongNameSignatureVerificationEx");
extern char mscoree_export_anchor_42 __asm__("StrongNameTokenFromAssembly");
extern char mscoree_export_anchor_43 __asm__("_CorDllMain");
extern char mscoree_export_anchor_44 __asm__("_CorExeMain");
extern char mscoree_export_anchor_45 __asm__("_CorExeMain2");
extern char mscoree_export_anchor_46 __asm__("_CorImageUnloading");
extern char mscoree_export_anchor_47 __asm__("_CorValidateImage");
__attribute__((used)) static const void *const mscoree_export_anchors[] = {
    &mscoree_export_anchor_0,
    &mscoree_export_anchor_1,
    &mscoree_export_anchor_2,
    &mscoree_export_anchor_3,
    &mscoree_export_anchor_4,
    &mscoree_export_anchor_5,
    &mscoree_export_anchor_6,
    &mscoree_export_anchor_7,
    &mscoree_export_anchor_8,
    &mscoree_export_anchor_9,
    &mscoree_export_anchor_10,
    &mscoree_export_anchor_11,
    &mscoree_export_anchor_12,
    &mscoree_export_anchor_13,
    &mscoree_export_anchor_14,
    &mscoree_export_anchor_15,
    &mscoree_export_anchor_16,
    &mscoree_export_anchor_17,
    &mscoree_export_anchor_18,
    &mscoree_export_anchor_19,
    &mscoree_export_anchor_20,
    &mscoree_export_anchor_21,
    &mscoree_export_anchor_22,
    &mscoree_export_anchor_23,
    &mscoree_export_anchor_24,
    &mscoree_export_anchor_25,
    &mscoree_export_anchor_26,
    &mscoree_export_anchor_27,
    &mscoree_export_anchor_28,
    &mscoree_export_anchor_29,
    &mscoree_export_anchor_30,
    &mscoree_export_anchor_31,
    &mscoree_export_anchor_32,
    &mscoree_export_anchor_33,
    &mscoree_export_anchor_34,
    &mscoree_export_anchor_35,
    &mscoree_export_anchor_36,
    &mscoree_export_anchor_37,
    &mscoree_export_anchor_38,
    &mscoree_export_anchor_39,
    &mscoree_export_anchor_40,
    &mscoree_export_anchor_41,
    &mscoree_export_anchor_42,
    &mscoree_export_anchor_43,
    &mscoree_export_anchor_44,
    &mscoree_export_anchor_45,
    &mscoree_export_anchor_46,
    &mscoree_export_anchor_47,
    0,
};
#elif defined(__aarch64__)
extern char mscoree_export_anchor_0 __asm__("CLRCreateInstance");
extern char mscoree_export_anchor_1 __asm__("ClrCreateManagedInstance");
extern char mscoree_export_anchor_2 __asm__("CoEEShutDownCOM");
extern char mscoree_export_anchor_3 __asm__("CoInitializeCor");
extern char mscoree_export_anchor_4 __asm__("CorBindToCurrentRuntime");
extern char mscoree_export_anchor_5 __asm__("CorBindToRuntimeEx");
extern char mscoree_export_anchor_6 __asm__("CorBindToRuntimeHost");
extern char mscoree_export_anchor_7 __asm__("CorExitProcess");
extern char mscoree_export_anchor_8 __asm__("CorGetSvc");
extern char mscoree_export_anchor_9 __asm__("CorIsLatestSvc");
extern char mscoree_export_anchor_10 __asm__("CreateConfigStream");
extern char mscoree_export_anchor_11 __asm__("CreateDebuggingInterfaceFromVersion");
extern char mscoree_export_anchor_12 __asm__("CreateInterface");
extern char mscoree_export_anchor_13 __asm__("DllCanUnloadNow");
extern char mscoree_export_anchor_14 __asm__("DllGetClassObject");
extern char mscoree_export_anchor_15 __asm__("DllRegisterServer");
extern char mscoree_export_anchor_16 __asm__("DllUnregisterServer");
extern char mscoree_export_anchor_17 __asm__("GetAssemblyMDImport");
extern char mscoree_export_anchor_18 __asm__("GetCORSystemDirectory");
extern char mscoree_export_anchor_19 __asm__("GetCORVersion");
extern char mscoree_export_anchor_20 __asm__("GetFileVersion");
extern char mscoree_export_anchor_21 __asm__("GetRealProcAddress");
extern char mscoree_export_anchor_22 __asm__("GetRequestedRuntimeInfo");
extern char mscoree_export_anchor_23 __asm__("GetRequestedRuntimeVersion");
extern char mscoree_export_anchor_24 __asm__("GetTokenForVTableEntry");
extern char mscoree_export_anchor_25 __asm__("GetVersionFromProcess");
extern char mscoree_export_anchor_26 __asm__("LoadLibraryShim");
extern char mscoree_export_anchor_27 __asm__("LoadStringRC");
extern char mscoree_export_anchor_28 __asm__("LoadStringRCEx");
extern char mscoree_export_anchor_29 __asm__("LockClrVersion");
extern char mscoree_export_anchor_30 __asm__("ND_CopyObjDst");
extern char mscoree_export_anchor_31 __asm__("ND_CopyObjSrc");
extern char mscoree_export_anchor_32 __asm__("ND_RI2");
extern char mscoree_export_anchor_33 __asm__("ND_RI4");
extern char mscoree_export_anchor_34 __asm__("ND_RI8");
extern char mscoree_export_anchor_35 __asm__("ND_RU1");
extern char mscoree_export_anchor_36 __asm__("ND_WI2");
extern char mscoree_export_anchor_37 __asm__("ND_WI4");
extern char mscoree_export_anchor_38 __asm__("ND_WI8");
extern char mscoree_export_anchor_39 __asm__("ND_WU1");
extern char mscoree_export_anchor_40 __asm__("StrongNameSignatureVerification");
extern char mscoree_export_anchor_41 __asm__("StrongNameSignatureVerificationEx");
extern char mscoree_export_anchor_42 __asm__("StrongNameTokenFromAssembly");
extern char mscoree_export_anchor_43 __asm__("_CorDllMain");
extern char mscoree_export_anchor_44 __asm__("_CorExeMain");
extern char mscoree_export_anchor_45 __asm__("_CorExeMain2");
extern char mscoree_export_anchor_46 __asm__("_CorImageUnloading");
extern char mscoree_export_anchor_47 __asm__("_CorValidateImage");
__attribute__((used)) static const void *const mscoree_export_anchors[] = {
    &mscoree_export_anchor_0,
    &mscoree_export_anchor_1,
    &mscoree_export_anchor_2,
    &mscoree_export_anchor_3,
    &mscoree_export_anchor_4,
    &mscoree_export_anchor_5,
    &mscoree_export_anchor_6,
    &mscoree_export_anchor_7,
    &mscoree_export_anchor_8,
    &mscoree_export_anchor_9,
    &mscoree_export_anchor_10,
    &mscoree_export_anchor_11,
    &mscoree_export_anchor_12,
    &mscoree_export_anchor_13,
    &mscoree_export_anchor_14,
    &mscoree_export_anchor_15,
    &mscoree_export_anchor_16,
    &mscoree_export_anchor_17,
    &mscoree_export_anchor_18,
    &mscoree_export_anchor_19,
    &mscoree_export_anchor_20,
    &mscoree_export_anchor_21,
    &mscoree_export_anchor_22,
    &mscoree_export_anchor_23,
    &mscoree_export_anchor_24,
    &mscoree_export_anchor_25,
    &mscoree_export_anchor_26,
    &mscoree_export_anchor_27,
    &mscoree_export_anchor_28,
    &mscoree_export_anchor_29,
    &mscoree_export_anchor_30,
    &mscoree_export_anchor_31,
    &mscoree_export_anchor_32,
    &mscoree_export_anchor_33,
    &mscoree_export_anchor_34,
    &mscoree_export_anchor_35,
    &mscoree_export_anchor_36,
    &mscoree_export_anchor_37,
    &mscoree_export_anchor_38,
    &mscoree_export_anchor_39,
    &mscoree_export_anchor_40,
    &mscoree_export_anchor_41,
    &mscoree_export_anchor_42,
    &mscoree_export_anchor_43,
    &mscoree_export_anchor_44,
    &mscoree_export_anchor_45,
    &mscoree_export_anchor_46,
    &mscoree_export_anchor_47,
    0,
};
#endif
