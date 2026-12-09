/* urlmon is Rust (sdk/lib/rust/urlmon-rust); a CMake target needs one TU. */
typedef int urlmon_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char urlmon_export_anchor_0 __asm__("_AsyncInstallDistributionUnit@36");
extern char urlmon_export_anchor_1 __asm__("_BindAsyncMoniker@20");
extern char urlmon_export_anchor_2 __asm__("_CoGetClassObjectFromURL@40");
extern char urlmon_export_anchor_3 __asm__("_CoInternetCombineIUri@20");
extern char urlmon_export_anchor_4 __asm__("_CoInternetCombineUrl@28");
extern char urlmon_export_anchor_5 __asm__("_CoInternetCombineUrlEx@20");
extern char urlmon_export_anchor_6 __asm__("_CoInternetCompareUrl@12");
extern char urlmon_export_anchor_7 __asm__("_CoInternetCreateSecurityManager@12");
extern char urlmon_export_anchor_8 __asm__("_CoInternetCreateZoneManager@12");
extern char urlmon_export_anchor_9 __asm__("_CoInternetGetSecurityUrl@16");
extern char urlmon_export_anchor_10 __asm__("_CoInternetGetSecurityUrlEx@16");
extern char urlmon_export_anchor_11 __asm__("_CoInternetGetSession@12");
extern char urlmon_export_anchor_12 __asm__("_CoInternetIsFeatureEnabled@8");
extern char urlmon_export_anchor_13 __asm__("_CoInternetIsFeatureEnabledForUrl@16");
extern char urlmon_export_anchor_14 __asm__("_CoInternetIsFeatureZoneElevationEnabled@16");
extern char urlmon_export_anchor_15 __asm__("_CoInternetParseIUri@28");
extern char urlmon_export_anchor_16 __asm__("_CoInternetParseUrl@28");
extern char urlmon_export_anchor_17 __asm__("_CoInternetQueryInfo@28");
extern char urlmon_export_anchor_18 __asm__("_CoInternetSetFeatureEnabled@12");
extern char urlmon_export_anchor_19 __asm__("_CompareSecurityIds@20");
extern char urlmon_export_anchor_20 __asm__("_CopyBindInfo@8");
extern char urlmon_export_anchor_21 __asm__("_CopyStgMedium@8");
extern char urlmon_export_anchor_22 __asm__("_CreateAsyncBindCtx@16");
extern char urlmon_export_anchor_23 __asm__("_CreateAsyncBindCtxEx@24");
extern char urlmon_export_anchor_24 __asm__("_CreateFormatEnumerator@12");
extern char urlmon_export_anchor_25 __asm__("_CreateIUriBuilder@16");
extern char urlmon_export_anchor_26 __asm__("_CreateURLMoniker@12");
extern char urlmon_export_anchor_27 __asm__("_CreateURLMonikerEx2@16");
extern char urlmon_export_anchor_28 __asm__("_CreateURLMonikerEx@16");
extern char urlmon_export_anchor_29 __asm__("_CreateUri@16");
extern char urlmon_export_anchor_30 __asm__("_CreateUriWithFragment@20");
extern char urlmon_export_anchor_31 __asm__("_DllCanUnloadNow@0");
extern char urlmon_export_anchor_32 __asm__("_DllGetClassObject@12");
extern char urlmon_export_anchor_33 __asm__("_DllInstall@8");
extern char urlmon_export_anchor_34 __asm__("_DllRegisterServer@0");
extern char urlmon_export_anchor_35 __asm__("_DllRegisterServerEx@0");
extern char urlmon_export_anchor_36 __asm__("_DllUnregisterServer@0");
extern char urlmon_export_anchor_37 __asm__("_Extract@8");
extern char urlmon_export_anchor_38 __asm__("_FaultInIEFeature@16");
extern char urlmon_export_anchor_39 __asm__("_FindMimeFromData@32");
extern char urlmon_export_anchor_40 __asm__("_GetClassFileOrMime@28");
extern char urlmon_export_anchor_41 __asm__("_GetIUriPriv@8");
extern char urlmon_export_anchor_42 __asm__("_GetSoftwareUpdateInfo@8");
extern char urlmon_export_anchor_43 __asm__("_HlinkNavigateString@8");
extern char urlmon_export_anchor_44 __asm__("_HlinkSimpleNavigateToMoniker@32");
extern char urlmon_export_anchor_45 __asm__("_HlinkSimpleNavigateToString@32");
extern char urlmon_export_anchor_46 __asm__("_IsAsyncMoniker@4");
extern char urlmon_export_anchor_47 __asm__("_IsLoggingEnabledA@4");
extern char urlmon_export_anchor_48 __asm__("_IsLoggingEnabledW@4");
extern char urlmon_export_anchor_49 __asm__("_IsValidURL@12");
extern char urlmon_export_anchor_50 __asm__("_MapBrowserEmulationModeToUserAgent@8");
extern char urlmon_export_anchor_51 __asm__("_MkParseDisplayNameEx@16");
extern char urlmon_export_anchor_52 __asm__("_ObtainUserAgentString@12");
extern char urlmon_export_anchor_53 __asm__("_RegisterBindStatusCallback@16");
extern char urlmon_export_anchor_54 __asm__("_RegisterFormatEnumerator@12");
extern char urlmon_export_anchor_55 __asm__("_RegisterMediaTypes@12");
extern char urlmon_export_anchor_56 __asm__("_ReleaseBindInfo@4");
extern char urlmon_export_anchor_57 __asm__("_RevokeBindStatusCallback@8");
extern char urlmon_export_anchor_58 __asm__("_RevokeFormatEnumerator@8");
extern char urlmon_export_anchor_59 __asm__("_ShouldShowIntranetWarningSecband@4");
extern char urlmon_export_anchor_60 __asm__("_URLDownloadToCacheFileA@24");
extern char urlmon_export_anchor_61 __asm__("_URLDownloadToCacheFileW@24");
extern char urlmon_export_anchor_62 __asm__("_URLDownloadToFileA@20");
extern char urlmon_export_anchor_63 __asm__("_URLDownloadToFileW@20");
extern char urlmon_export_anchor_64 __asm__("_URLOpenBlockingStreamA@20");
extern char urlmon_export_anchor_65 __asm__("_URLOpenBlockingStreamW@20");
extern char urlmon_export_anchor_66 __asm__("_URLOpenPullStreamW@16");
extern char urlmon_export_anchor_67 __asm__("_URLOpenStreamA@16");
extern char urlmon_export_anchor_68 __asm__("_URLOpenStreamW@16");
extern char urlmon_export_anchor_69 __asm__("_UrlMkGetSessionOption@20");
extern char urlmon_export_anchor_70 __asm__("_UrlMkSetSessionOption@16");
__attribute__((used)) static const void *const urlmon_export_anchors[] = {
    &urlmon_export_anchor_0,
    &urlmon_export_anchor_1,
    &urlmon_export_anchor_2,
    &urlmon_export_anchor_3,
    &urlmon_export_anchor_4,
    &urlmon_export_anchor_5,
    &urlmon_export_anchor_6,
    &urlmon_export_anchor_7,
    &urlmon_export_anchor_8,
    &urlmon_export_anchor_9,
    &urlmon_export_anchor_10,
    &urlmon_export_anchor_11,
    &urlmon_export_anchor_12,
    &urlmon_export_anchor_13,
    &urlmon_export_anchor_14,
    &urlmon_export_anchor_15,
    &urlmon_export_anchor_16,
    &urlmon_export_anchor_17,
    &urlmon_export_anchor_18,
    &urlmon_export_anchor_19,
    &urlmon_export_anchor_20,
    &urlmon_export_anchor_21,
    &urlmon_export_anchor_22,
    &urlmon_export_anchor_23,
    &urlmon_export_anchor_24,
    &urlmon_export_anchor_25,
    &urlmon_export_anchor_26,
    &urlmon_export_anchor_27,
    &urlmon_export_anchor_28,
    &urlmon_export_anchor_29,
    &urlmon_export_anchor_30,
    &urlmon_export_anchor_31,
    &urlmon_export_anchor_32,
    &urlmon_export_anchor_33,
    &urlmon_export_anchor_34,
    &urlmon_export_anchor_35,
    &urlmon_export_anchor_36,
    &urlmon_export_anchor_37,
    &urlmon_export_anchor_38,
    &urlmon_export_anchor_39,
    &urlmon_export_anchor_40,
    &urlmon_export_anchor_41,
    &urlmon_export_anchor_42,
    &urlmon_export_anchor_43,
    &urlmon_export_anchor_44,
    &urlmon_export_anchor_45,
    &urlmon_export_anchor_46,
    &urlmon_export_anchor_47,
    &urlmon_export_anchor_48,
    &urlmon_export_anchor_49,
    &urlmon_export_anchor_50,
    &urlmon_export_anchor_51,
    &urlmon_export_anchor_52,
    &urlmon_export_anchor_53,
    &urlmon_export_anchor_54,
    &urlmon_export_anchor_55,
    &urlmon_export_anchor_56,
    &urlmon_export_anchor_57,
    &urlmon_export_anchor_58,
    &urlmon_export_anchor_59,
    &urlmon_export_anchor_60,
    &urlmon_export_anchor_61,
    &urlmon_export_anchor_62,
    &urlmon_export_anchor_63,
    &urlmon_export_anchor_64,
    &urlmon_export_anchor_65,
    &urlmon_export_anchor_66,
    &urlmon_export_anchor_67,
    &urlmon_export_anchor_68,
    &urlmon_export_anchor_69,
    &urlmon_export_anchor_70,
    0,
};
#elif defined(__x86_64__)
extern char urlmon_export_anchor_0 __asm__("AsyncInstallDistributionUnit");
extern char urlmon_export_anchor_1 __asm__("BindAsyncMoniker");
extern char urlmon_export_anchor_2 __asm__("CoGetClassObjectFromURL");
extern char urlmon_export_anchor_3 __asm__("CoInternetCombineIUri");
extern char urlmon_export_anchor_4 __asm__("CoInternetCombineUrl");
extern char urlmon_export_anchor_5 __asm__("CoInternetCombineUrlEx");
extern char urlmon_export_anchor_6 __asm__("CoInternetCompareUrl");
extern char urlmon_export_anchor_7 __asm__("CoInternetCreateSecurityManager");
extern char urlmon_export_anchor_8 __asm__("CoInternetCreateZoneManager");
extern char urlmon_export_anchor_9 __asm__("CoInternetGetSecurityUrl");
extern char urlmon_export_anchor_10 __asm__("CoInternetGetSecurityUrlEx");
extern char urlmon_export_anchor_11 __asm__("CoInternetGetSession");
extern char urlmon_export_anchor_12 __asm__("CoInternetIsFeatureEnabled");
extern char urlmon_export_anchor_13 __asm__("CoInternetIsFeatureEnabledForUrl");
extern char urlmon_export_anchor_14 __asm__("CoInternetIsFeatureZoneElevationEnabled");
extern char urlmon_export_anchor_15 __asm__("CoInternetParseIUri");
extern char urlmon_export_anchor_16 __asm__("CoInternetParseUrl");
extern char urlmon_export_anchor_17 __asm__("CoInternetQueryInfo");
extern char urlmon_export_anchor_18 __asm__("CoInternetSetFeatureEnabled");
extern char urlmon_export_anchor_19 __asm__("CompareSecurityIds");
extern char urlmon_export_anchor_20 __asm__("CopyBindInfo");
extern char urlmon_export_anchor_21 __asm__("CopyStgMedium");
extern char urlmon_export_anchor_22 __asm__("CreateAsyncBindCtx");
extern char urlmon_export_anchor_23 __asm__("CreateAsyncBindCtxEx");
extern char urlmon_export_anchor_24 __asm__("CreateFormatEnumerator");
extern char urlmon_export_anchor_25 __asm__("CreateIUriBuilder");
extern char urlmon_export_anchor_26 __asm__("CreateURLMoniker");
extern char urlmon_export_anchor_27 __asm__("CreateURLMonikerEx");
extern char urlmon_export_anchor_28 __asm__("CreateURLMonikerEx2");
extern char urlmon_export_anchor_29 __asm__("CreateUri");
extern char urlmon_export_anchor_30 __asm__("CreateUriWithFragment");
extern char urlmon_export_anchor_31 __asm__("DllCanUnloadNow");
extern char urlmon_export_anchor_32 __asm__("DllGetClassObject");
extern char urlmon_export_anchor_33 __asm__("DllInstall");
extern char urlmon_export_anchor_34 __asm__("DllRegisterServer");
extern char urlmon_export_anchor_35 __asm__("DllRegisterServerEx");
extern char urlmon_export_anchor_36 __asm__("DllUnregisterServer");
extern char urlmon_export_anchor_37 __asm__("Extract");
extern char urlmon_export_anchor_38 __asm__("FaultInIEFeature");
extern char urlmon_export_anchor_39 __asm__("FindMimeFromData");
extern char urlmon_export_anchor_40 __asm__("GetClassFileOrMime");
extern char urlmon_export_anchor_41 __asm__("GetIUriPriv");
extern char urlmon_export_anchor_42 __asm__("GetSoftwareUpdateInfo");
extern char urlmon_export_anchor_43 __asm__("HlinkNavigateString");
extern char urlmon_export_anchor_44 __asm__("HlinkSimpleNavigateToMoniker");
extern char urlmon_export_anchor_45 __asm__("HlinkSimpleNavigateToString");
extern char urlmon_export_anchor_46 __asm__("IsAsyncMoniker");
extern char urlmon_export_anchor_47 __asm__("IsLoggingEnabledA");
extern char urlmon_export_anchor_48 __asm__("IsLoggingEnabledW");
extern char urlmon_export_anchor_49 __asm__("IsValidURL");
extern char urlmon_export_anchor_50 __asm__("MapBrowserEmulationModeToUserAgent");
extern char urlmon_export_anchor_51 __asm__("MkParseDisplayNameEx");
extern char urlmon_export_anchor_52 __asm__("ObtainUserAgentString");
extern char urlmon_export_anchor_53 __asm__("RegisterBindStatusCallback");
extern char urlmon_export_anchor_54 __asm__("RegisterFormatEnumerator");
extern char urlmon_export_anchor_55 __asm__("RegisterMediaTypes");
extern char urlmon_export_anchor_56 __asm__("ReleaseBindInfo");
extern char urlmon_export_anchor_57 __asm__("RevokeBindStatusCallback");
extern char urlmon_export_anchor_58 __asm__("RevokeFormatEnumerator");
extern char urlmon_export_anchor_59 __asm__("ShouldShowIntranetWarningSecband");
extern char urlmon_export_anchor_60 __asm__("URLDownloadToCacheFileA");
extern char urlmon_export_anchor_61 __asm__("URLDownloadToCacheFileW");
extern char urlmon_export_anchor_62 __asm__("URLDownloadToFileA");
extern char urlmon_export_anchor_63 __asm__("URLDownloadToFileW");
extern char urlmon_export_anchor_64 __asm__("URLOpenBlockingStreamA");
extern char urlmon_export_anchor_65 __asm__("URLOpenBlockingStreamW");
extern char urlmon_export_anchor_66 __asm__("URLOpenPullStreamW");
extern char urlmon_export_anchor_67 __asm__("URLOpenStreamA");
extern char urlmon_export_anchor_68 __asm__("URLOpenStreamW");
extern char urlmon_export_anchor_69 __asm__("UrlMkGetSessionOption");
extern char urlmon_export_anchor_70 __asm__("UrlMkSetSessionOption");
__attribute__((used)) static const void *const urlmon_export_anchors[] = {
    &urlmon_export_anchor_0,
    &urlmon_export_anchor_1,
    &urlmon_export_anchor_2,
    &urlmon_export_anchor_3,
    &urlmon_export_anchor_4,
    &urlmon_export_anchor_5,
    &urlmon_export_anchor_6,
    &urlmon_export_anchor_7,
    &urlmon_export_anchor_8,
    &urlmon_export_anchor_9,
    &urlmon_export_anchor_10,
    &urlmon_export_anchor_11,
    &urlmon_export_anchor_12,
    &urlmon_export_anchor_13,
    &urlmon_export_anchor_14,
    &urlmon_export_anchor_15,
    &urlmon_export_anchor_16,
    &urlmon_export_anchor_17,
    &urlmon_export_anchor_18,
    &urlmon_export_anchor_19,
    &urlmon_export_anchor_20,
    &urlmon_export_anchor_21,
    &urlmon_export_anchor_22,
    &urlmon_export_anchor_23,
    &urlmon_export_anchor_24,
    &urlmon_export_anchor_25,
    &urlmon_export_anchor_26,
    &urlmon_export_anchor_27,
    &urlmon_export_anchor_28,
    &urlmon_export_anchor_29,
    &urlmon_export_anchor_30,
    &urlmon_export_anchor_31,
    &urlmon_export_anchor_32,
    &urlmon_export_anchor_33,
    &urlmon_export_anchor_34,
    &urlmon_export_anchor_35,
    &urlmon_export_anchor_36,
    &urlmon_export_anchor_37,
    &urlmon_export_anchor_38,
    &urlmon_export_anchor_39,
    &urlmon_export_anchor_40,
    &urlmon_export_anchor_41,
    &urlmon_export_anchor_42,
    &urlmon_export_anchor_43,
    &urlmon_export_anchor_44,
    &urlmon_export_anchor_45,
    &urlmon_export_anchor_46,
    &urlmon_export_anchor_47,
    &urlmon_export_anchor_48,
    &urlmon_export_anchor_49,
    &urlmon_export_anchor_50,
    &urlmon_export_anchor_51,
    &urlmon_export_anchor_52,
    &urlmon_export_anchor_53,
    &urlmon_export_anchor_54,
    &urlmon_export_anchor_55,
    &urlmon_export_anchor_56,
    &urlmon_export_anchor_57,
    &urlmon_export_anchor_58,
    &urlmon_export_anchor_59,
    &urlmon_export_anchor_60,
    &urlmon_export_anchor_61,
    &urlmon_export_anchor_62,
    &urlmon_export_anchor_63,
    &urlmon_export_anchor_64,
    &urlmon_export_anchor_65,
    &urlmon_export_anchor_66,
    &urlmon_export_anchor_67,
    &urlmon_export_anchor_68,
    &urlmon_export_anchor_69,
    &urlmon_export_anchor_70,
    0,
};
#elif defined(__aarch64__)
extern char urlmon_export_anchor_0 __asm__("AsyncInstallDistributionUnit");
extern char urlmon_export_anchor_1 __asm__("BindAsyncMoniker");
extern char urlmon_export_anchor_2 __asm__("CoGetClassObjectFromURL");
extern char urlmon_export_anchor_3 __asm__("CoInternetCombineIUri");
extern char urlmon_export_anchor_4 __asm__("CoInternetCombineUrl");
extern char urlmon_export_anchor_5 __asm__("CoInternetCombineUrlEx");
extern char urlmon_export_anchor_6 __asm__("CoInternetCompareUrl");
extern char urlmon_export_anchor_7 __asm__("CoInternetCreateSecurityManager");
extern char urlmon_export_anchor_8 __asm__("CoInternetCreateZoneManager");
extern char urlmon_export_anchor_9 __asm__("CoInternetGetSecurityUrl");
extern char urlmon_export_anchor_10 __asm__("CoInternetGetSecurityUrlEx");
extern char urlmon_export_anchor_11 __asm__("CoInternetGetSession");
extern char urlmon_export_anchor_12 __asm__("CoInternetIsFeatureEnabled");
extern char urlmon_export_anchor_13 __asm__("CoInternetIsFeatureEnabledForUrl");
extern char urlmon_export_anchor_14 __asm__("CoInternetIsFeatureZoneElevationEnabled");
extern char urlmon_export_anchor_15 __asm__("CoInternetParseIUri");
extern char urlmon_export_anchor_16 __asm__("CoInternetParseUrl");
extern char urlmon_export_anchor_17 __asm__("CoInternetQueryInfo");
extern char urlmon_export_anchor_18 __asm__("CoInternetSetFeatureEnabled");
extern char urlmon_export_anchor_19 __asm__("CompareSecurityIds");
extern char urlmon_export_anchor_20 __asm__("CopyBindInfo");
extern char urlmon_export_anchor_21 __asm__("CopyStgMedium");
extern char urlmon_export_anchor_22 __asm__("CreateAsyncBindCtx");
extern char urlmon_export_anchor_23 __asm__("CreateAsyncBindCtxEx");
extern char urlmon_export_anchor_24 __asm__("CreateFormatEnumerator");
extern char urlmon_export_anchor_25 __asm__("CreateIUriBuilder");
extern char urlmon_export_anchor_26 __asm__("CreateURLMoniker");
extern char urlmon_export_anchor_27 __asm__("CreateURLMonikerEx");
extern char urlmon_export_anchor_28 __asm__("CreateURLMonikerEx2");
extern char urlmon_export_anchor_29 __asm__("CreateUri");
extern char urlmon_export_anchor_30 __asm__("CreateUriWithFragment");
extern char urlmon_export_anchor_31 __asm__("DllCanUnloadNow");
extern char urlmon_export_anchor_32 __asm__("DllGetClassObject");
extern char urlmon_export_anchor_33 __asm__("DllInstall");
extern char urlmon_export_anchor_34 __asm__("DllRegisterServer");
extern char urlmon_export_anchor_35 __asm__("DllRegisterServerEx");
extern char urlmon_export_anchor_36 __asm__("DllUnregisterServer");
extern char urlmon_export_anchor_37 __asm__("Extract");
extern char urlmon_export_anchor_38 __asm__("FaultInIEFeature");
extern char urlmon_export_anchor_39 __asm__("FindMimeFromData");
extern char urlmon_export_anchor_40 __asm__("GetClassFileOrMime");
extern char urlmon_export_anchor_41 __asm__("GetIUriPriv");
extern char urlmon_export_anchor_42 __asm__("GetSoftwareUpdateInfo");
extern char urlmon_export_anchor_43 __asm__("HlinkNavigateString");
extern char urlmon_export_anchor_44 __asm__("HlinkSimpleNavigateToMoniker");
extern char urlmon_export_anchor_45 __asm__("HlinkSimpleNavigateToString");
extern char urlmon_export_anchor_46 __asm__("IsAsyncMoniker");
extern char urlmon_export_anchor_47 __asm__("IsLoggingEnabledA");
extern char urlmon_export_anchor_48 __asm__("IsLoggingEnabledW");
extern char urlmon_export_anchor_49 __asm__("IsValidURL");
extern char urlmon_export_anchor_50 __asm__("MapBrowserEmulationModeToUserAgent");
extern char urlmon_export_anchor_51 __asm__("MkParseDisplayNameEx");
extern char urlmon_export_anchor_52 __asm__("ObtainUserAgentString");
extern char urlmon_export_anchor_53 __asm__("RegisterBindStatusCallback");
extern char urlmon_export_anchor_54 __asm__("RegisterFormatEnumerator");
extern char urlmon_export_anchor_55 __asm__("RegisterMediaTypes");
extern char urlmon_export_anchor_56 __asm__("ReleaseBindInfo");
extern char urlmon_export_anchor_57 __asm__("RevokeBindStatusCallback");
extern char urlmon_export_anchor_58 __asm__("RevokeFormatEnumerator");
extern char urlmon_export_anchor_59 __asm__("ShouldShowIntranetWarningSecband");
extern char urlmon_export_anchor_60 __asm__("URLDownloadToCacheFileA");
extern char urlmon_export_anchor_61 __asm__("URLDownloadToCacheFileW");
extern char urlmon_export_anchor_62 __asm__("URLDownloadToFileA");
extern char urlmon_export_anchor_63 __asm__("URLDownloadToFileW");
extern char urlmon_export_anchor_64 __asm__("URLOpenBlockingStreamA");
extern char urlmon_export_anchor_65 __asm__("URLOpenBlockingStreamW");
extern char urlmon_export_anchor_66 __asm__("URLOpenPullStreamW");
extern char urlmon_export_anchor_67 __asm__("URLOpenStreamA");
extern char urlmon_export_anchor_68 __asm__("URLOpenStreamW");
extern char urlmon_export_anchor_69 __asm__("UrlMkGetSessionOption");
extern char urlmon_export_anchor_70 __asm__("UrlMkSetSessionOption");
__attribute__((used)) static const void *const urlmon_export_anchors[] = {
    &urlmon_export_anchor_0,
    &urlmon_export_anchor_1,
    &urlmon_export_anchor_2,
    &urlmon_export_anchor_3,
    &urlmon_export_anchor_4,
    &urlmon_export_anchor_5,
    &urlmon_export_anchor_6,
    &urlmon_export_anchor_7,
    &urlmon_export_anchor_8,
    &urlmon_export_anchor_9,
    &urlmon_export_anchor_10,
    &urlmon_export_anchor_11,
    &urlmon_export_anchor_12,
    &urlmon_export_anchor_13,
    &urlmon_export_anchor_14,
    &urlmon_export_anchor_15,
    &urlmon_export_anchor_16,
    &urlmon_export_anchor_17,
    &urlmon_export_anchor_18,
    &urlmon_export_anchor_19,
    &urlmon_export_anchor_20,
    &urlmon_export_anchor_21,
    &urlmon_export_anchor_22,
    &urlmon_export_anchor_23,
    &urlmon_export_anchor_24,
    &urlmon_export_anchor_25,
    &urlmon_export_anchor_26,
    &urlmon_export_anchor_27,
    &urlmon_export_anchor_28,
    &urlmon_export_anchor_29,
    &urlmon_export_anchor_30,
    &urlmon_export_anchor_31,
    &urlmon_export_anchor_32,
    &urlmon_export_anchor_33,
    &urlmon_export_anchor_34,
    &urlmon_export_anchor_35,
    &urlmon_export_anchor_36,
    &urlmon_export_anchor_37,
    &urlmon_export_anchor_38,
    &urlmon_export_anchor_39,
    &urlmon_export_anchor_40,
    &urlmon_export_anchor_41,
    &urlmon_export_anchor_42,
    &urlmon_export_anchor_43,
    &urlmon_export_anchor_44,
    &urlmon_export_anchor_45,
    &urlmon_export_anchor_46,
    &urlmon_export_anchor_47,
    &urlmon_export_anchor_48,
    &urlmon_export_anchor_49,
    &urlmon_export_anchor_50,
    &urlmon_export_anchor_51,
    &urlmon_export_anchor_52,
    &urlmon_export_anchor_53,
    &urlmon_export_anchor_54,
    &urlmon_export_anchor_55,
    &urlmon_export_anchor_56,
    &urlmon_export_anchor_57,
    &urlmon_export_anchor_58,
    &urlmon_export_anchor_59,
    &urlmon_export_anchor_60,
    &urlmon_export_anchor_61,
    &urlmon_export_anchor_62,
    &urlmon_export_anchor_63,
    &urlmon_export_anchor_64,
    &urlmon_export_anchor_65,
    &urlmon_export_anchor_66,
    &urlmon_export_anchor_67,
    &urlmon_export_anchor_68,
    &urlmon_export_anchor_69,
    &urlmon_export_anchor_70,
    0,
};
#endif
