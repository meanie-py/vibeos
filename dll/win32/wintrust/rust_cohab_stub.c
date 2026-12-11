/* wintrust is Rust (sdk/lib/rust/wintrust-rust); a CMake target needs one TU. */
typedef int wintrust_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char wintrust_export_anchor_0 __asm__("_CryptCATAdminAcquireContext2@20");
extern char wintrust_export_anchor_1 __asm__("_CryptCATAdminAcquireContext@12");
extern char wintrust_export_anchor_2 __asm__("_CryptCATAdminAddCatalog@16");
extern char wintrust_export_anchor_3 __asm__("_CryptCATAdminCalcHashFromFileHandle2@20");
extern char wintrust_export_anchor_4 __asm__("_CryptCATAdminCalcHashFromFileHandle@16");
extern char wintrust_export_anchor_5 __asm__("_CryptCATAdminEnumCatalogFromHash@20");
extern char wintrust_export_anchor_6 __asm__("_CryptCATAdminReleaseCatalogContext@12");
extern char wintrust_export_anchor_7 __asm__("_CryptCATAdminReleaseContext@8");
extern char wintrust_export_anchor_8 __asm__("_CryptCATAdminRemoveCatalog@12");
extern char wintrust_export_anchor_9 __asm__("_CryptCATAdminResolveCatalogPath@16");
extern char wintrust_export_anchor_10 __asm__("_CryptCATCDFClose@4");
extern char wintrust_export_anchor_11 __asm__("_CryptCATCDFEnumCatAttributes@12");
extern char wintrust_export_anchor_12 __asm__("_CryptCATCDFEnumMembersByCDFTagEx@24");
extern char wintrust_export_anchor_13 __asm__("_CryptCATCDFOpen@8");
extern char wintrust_export_anchor_14 __asm__("_CryptCATCatalogInfoFromContext@12");
extern char wintrust_export_anchor_15 __asm__("_CryptCATClose@4");
extern char wintrust_export_anchor_16 __asm__("_CryptCATEnumerateAttr@12");
extern char wintrust_export_anchor_17 __asm__("_CryptCATEnumerateCatAttr@8");
extern char wintrust_export_anchor_18 __asm__("_CryptCATEnumerateMember@8");
extern char wintrust_export_anchor_19 __asm__("_CryptCATGetAttrInfo@12");
extern char wintrust_export_anchor_20 __asm__("_CryptCATGetCatAttrInfo@8");
extern char wintrust_export_anchor_21 __asm__("_CryptCATGetMemberInfo@8");
extern char wintrust_export_anchor_22 __asm__("_CryptCATOpen@20");
extern char wintrust_export_anchor_23 __asm__("_CryptCATPersistStore@4");
extern char wintrust_export_anchor_24 __asm__("_CryptCATPutAttrInfo@24");
extern char wintrust_export_anchor_25 __asm__("_CryptCATPutCatAttrInfo@20");
extern char wintrust_export_anchor_26 __asm__("_CryptCATPutMemberInfo@28");
extern char wintrust_export_anchor_27 __asm__("_CryptSIPCreateIndirectData@12");
extern char wintrust_export_anchor_28 __asm__("_CryptSIPGetSignedDataMsg@20");
extern char wintrust_export_anchor_29 __asm__("_CryptSIPPutSignedDataMsg@20");
extern char wintrust_export_anchor_30 __asm__("_CryptSIPRemoveSignedDataMsg@8");
extern char wintrust_export_anchor_31 __asm__("_CryptSIPVerifyIndirectData@8");
extern char wintrust_export_anchor_32 __asm__("_DllRegisterServer@0");
extern char wintrust_export_anchor_33 __asm__("_DllUnregisterServer@0");
extern char wintrust_export_anchor_34 __asm__("_DriverCleanupPolicy@4");
extern char wintrust_export_anchor_35 __asm__("_DriverFinalPolicy@4");
extern char wintrust_export_anchor_36 __asm__("_DriverInitializePolicy@4");
extern char wintrust_export_anchor_37 __asm__("_FindCertsByIssuer@28");
extern char wintrust_export_anchor_38 __asm__("_GenericChainCertificateTrust@4");
extern char wintrust_export_anchor_39 __asm__("_GenericChainFinalProv@4");
extern char wintrust_export_anchor_40 __asm__("_HTTPSCertificateTrust@4");
extern char wintrust_export_anchor_41 __asm__("_HTTPSFinalProv@4");
extern char wintrust_export_anchor_42 __asm__("_IsCatalogFile@8");
extern char wintrust_export_anchor_43 __asm__("_OpenPersonalTrustDBDialog@4");
extern char wintrust_export_anchor_44 __asm__("_SoftpubAuthenticode@4");
extern char wintrust_export_anchor_45 __asm__("_SoftpubCheckCert@16");
extern char wintrust_export_anchor_46 __asm__("_SoftpubCleanup@4");
extern char wintrust_export_anchor_47 __asm__("_SoftpubDefCertInit@4");
extern char wintrust_export_anchor_48 __asm__("_SoftpubDllRegisterServer@0");
extern char wintrust_export_anchor_49 __asm__("_SoftpubDllUnregisterServer@0");
extern char wintrust_export_anchor_50 __asm__("_SoftpubInitialize@4");
extern char wintrust_export_anchor_51 __asm__("_SoftpubLoadMessage@4");
extern char wintrust_export_anchor_52 __asm__("_SoftpubLoadSignature@4");
extern char wintrust_export_anchor_53 __asm__("_TrustIsCertificateSelfSigned@4");
extern char wintrust_export_anchor_54 __asm__("_WTHelperCertCheckValidSignature@4");
extern char wintrust_export_anchor_55 __asm__("_WTHelperGetFileHandle@4");
extern char wintrust_export_anchor_56 __asm__("_WTHelperGetFileName@4");
extern char wintrust_export_anchor_57 __asm__("_WTHelperGetKnownUsages@8");
extern char wintrust_export_anchor_58 __asm__("_WTHelperGetProvCertFromChain@8");
extern char wintrust_export_anchor_59 __asm__("_WTHelperGetProvPrivateDataFromChain@8");
extern char wintrust_export_anchor_60 __asm__("_WTHelperGetProvSignerFromChain@16");
extern char wintrust_export_anchor_61 __asm__("_WTHelperProvDataFromStateData@4");
extern char wintrust_export_anchor_62 __asm__("_WVTAsn1CatMemberInfoDecode@28");
extern char wintrust_export_anchor_63 __asm__("_WVTAsn1CatMemberInfoEncode@20");
extern char wintrust_export_anchor_64 __asm__("_WVTAsn1CatNameValueDecode@28");
extern char wintrust_export_anchor_65 __asm__("_WVTAsn1CatNameValueEncode@20");
extern char wintrust_export_anchor_66 __asm__("_WVTAsn1SpcFinancialCriteriaInfoDecode@28");
extern char wintrust_export_anchor_67 __asm__("_WVTAsn1SpcFinancialCriteriaInfoEncode@20");
extern char wintrust_export_anchor_68 __asm__("_WVTAsn1SpcIndirectDataContentDecode@28");
extern char wintrust_export_anchor_69 __asm__("_WVTAsn1SpcIndirectDataContentEncode@20");
extern char wintrust_export_anchor_70 __asm__("_WVTAsn1SpcLinkDecode@28");
extern char wintrust_export_anchor_71 __asm__("_WVTAsn1SpcLinkEncode@20");
extern char wintrust_export_anchor_72 __asm__("_WVTAsn1SpcPeImageDataDecode@28");
extern char wintrust_export_anchor_73 __asm__("_WVTAsn1SpcPeImageDataEncode@20");
extern char wintrust_export_anchor_74 __asm__("_WVTAsn1SpcSpOpusInfoDecode@28");
extern char wintrust_export_anchor_75 __asm__("_WVTAsn1SpcSpOpusInfoEncode@20");
extern char wintrust_export_anchor_76 __asm__("_WinVerifyTrust@12");
extern char wintrust_export_anchor_77 __asm__("_WinVerifyTrustEx@12");
extern char wintrust_export_anchor_78 __asm__("_WintrustAddActionID@12");
extern char wintrust_export_anchor_79 __asm__("_WintrustAddDefaultForUsage@8");
extern char wintrust_export_anchor_80 __asm__("_WintrustCertificateTrust@4");
extern char wintrust_export_anchor_81 __asm__("_WintrustGetRegPolicyFlags@4");
extern char wintrust_export_anchor_82 __asm__("_WintrustLoadFunctionPointers@8");
extern char wintrust_export_anchor_83 __asm__("_WintrustRemoveActionID@4");
extern char wintrust_export_anchor_84 __asm__("_WintrustSetRegPolicyFlags@4");
extern char wintrust_export_anchor_85 __asm__("_mscat32DllRegisterServer@0");
extern char wintrust_export_anchor_86 __asm__("_mscat32DllUnregisterServer@0");
extern char wintrust_export_anchor_87 __asm__("_mssip32DllRegisterServer@0");
extern char wintrust_export_anchor_88 __asm__("_mssip32DllUnregisterServer@0");
__attribute__((used)) static const void *const wintrust_export_anchors[] = {
    &wintrust_export_anchor_0,
    &wintrust_export_anchor_1,
    &wintrust_export_anchor_2,
    &wintrust_export_anchor_3,
    &wintrust_export_anchor_4,
    &wintrust_export_anchor_5,
    &wintrust_export_anchor_6,
    &wintrust_export_anchor_7,
    &wintrust_export_anchor_8,
    &wintrust_export_anchor_9,
    &wintrust_export_anchor_10,
    &wintrust_export_anchor_11,
    &wintrust_export_anchor_12,
    &wintrust_export_anchor_13,
    &wintrust_export_anchor_14,
    &wintrust_export_anchor_15,
    &wintrust_export_anchor_16,
    &wintrust_export_anchor_17,
    &wintrust_export_anchor_18,
    &wintrust_export_anchor_19,
    &wintrust_export_anchor_20,
    &wintrust_export_anchor_21,
    &wintrust_export_anchor_22,
    &wintrust_export_anchor_23,
    &wintrust_export_anchor_24,
    &wintrust_export_anchor_25,
    &wintrust_export_anchor_26,
    &wintrust_export_anchor_27,
    &wintrust_export_anchor_28,
    &wintrust_export_anchor_29,
    &wintrust_export_anchor_30,
    &wintrust_export_anchor_31,
    &wintrust_export_anchor_32,
    &wintrust_export_anchor_33,
    &wintrust_export_anchor_34,
    &wintrust_export_anchor_35,
    &wintrust_export_anchor_36,
    &wintrust_export_anchor_37,
    &wintrust_export_anchor_38,
    &wintrust_export_anchor_39,
    &wintrust_export_anchor_40,
    &wintrust_export_anchor_41,
    &wintrust_export_anchor_42,
    &wintrust_export_anchor_43,
    &wintrust_export_anchor_44,
    &wintrust_export_anchor_45,
    &wintrust_export_anchor_46,
    &wintrust_export_anchor_47,
    &wintrust_export_anchor_48,
    &wintrust_export_anchor_49,
    &wintrust_export_anchor_50,
    &wintrust_export_anchor_51,
    &wintrust_export_anchor_52,
    &wintrust_export_anchor_53,
    &wintrust_export_anchor_54,
    &wintrust_export_anchor_55,
    &wintrust_export_anchor_56,
    &wintrust_export_anchor_57,
    &wintrust_export_anchor_58,
    &wintrust_export_anchor_59,
    &wintrust_export_anchor_60,
    &wintrust_export_anchor_61,
    &wintrust_export_anchor_62,
    &wintrust_export_anchor_63,
    &wintrust_export_anchor_64,
    &wintrust_export_anchor_65,
    &wintrust_export_anchor_66,
    &wintrust_export_anchor_67,
    &wintrust_export_anchor_68,
    &wintrust_export_anchor_69,
    &wintrust_export_anchor_70,
    &wintrust_export_anchor_71,
    &wintrust_export_anchor_72,
    &wintrust_export_anchor_73,
    &wintrust_export_anchor_74,
    &wintrust_export_anchor_75,
    &wintrust_export_anchor_76,
    &wintrust_export_anchor_77,
    &wintrust_export_anchor_78,
    &wintrust_export_anchor_79,
    &wintrust_export_anchor_80,
    &wintrust_export_anchor_81,
    &wintrust_export_anchor_82,
    &wintrust_export_anchor_83,
    &wintrust_export_anchor_84,
    &wintrust_export_anchor_85,
    &wintrust_export_anchor_86,
    &wintrust_export_anchor_87,
    &wintrust_export_anchor_88,
    0,
};
#elif defined(__x86_64__)
extern char wintrust_export_anchor_0 __asm__("CryptCATAdminAcquireContext");
extern char wintrust_export_anchor_1 __asm__("CryptCATAdminAcquireContext2");
extern char wintrust_export_anchor_2 __asm__("CryptCATAdminAddCatalog");
extern char wintrust_export_anchor_3 __asm__("CryptCATAdminCalcHashFromFileHandle");
extern char wintrust_export_anchor_4 __asm__("CryptCATAdminCalcHashFromFileHandle2");
extern char wintrust_export_anchor_5 __asm__("CryptCATAdminEnumCatalogFromHash");
extern char wintrust_export_anchor_6 __asm__("CryptCATAdminReleaseCatalogContext");
extern char wintrust_export_anchor_7 __asm__("CryptCATAdminReleaseContext");
extern char wintrust_export_anchor_8 __asm__("CryptCATAdminRemoveCatalog");
extern char wintrust_export_anchor_9 __asm__("CryptCATAdminResolveCatalogPath");
extern char wintrust_export_anchor_10 __asm__("CryptCATCDFClose");
extern char wintrust_export_anchor_11 __asm__("CryptCATCDFEnumCatAttributes");
extern char wintrust_export_anchor_12 __asm__("CryptCATCDFEnumMembersByCDFTagEx");
extern char wintrust_export_anchor_13 __asm__("CryptCATCDFOpen");
extern char wintrust_export_anchor_14 __asm__("CryptCATCatalogInfoFromContext");
extern char wintrust_export_anchor_15 __asm__("CryptCATClose");
extern char wintrust_export_anchor_16 __asm__("CryptCATEnumerateAttr");
extern char wintrust_export_anchor_17 __asm__("CryptCATEnumerateCatAttr");
extern char wintrust_export_anchor_18 __asm__("CryptCATEnumerateMember");
extern char wintrust_export_anchor_19 __asm__("CryptCATGetAttrInfo");
extern char wintrust_export_anchor_20 __asm__("CryptCATGetCatAttrInfo");
extern char wintrust_export_anchor_21 __asm__("CryptCATGetMemberInfo");
extern char wintrust_export_anchor_22 __asm__("CryptCATOpen");
extern char wintrust_export_anchor_23 __asm__("CryptCATPersistStore");
extern char wintrust_export_anchor_24 __asm__("CryptCATPutAttrInfo");
extern char wintrust_export_anchor_25 __asm__("CryptCATPutCatAttrInfo");
extern char wintrust_export_anchor_26 __asm__("CryptCATPutMemberInfo");
extern char wintrust_export_anchor_27 __asm__("CryptSIPCreateIndirectData");
extern char wintrust_export_anchor_28 __asm__("CryptSIPGetSignedDataMsg");
extern char wintrust_export_anchor_29 __asm__("CryptSIPPutSignedDataMsg");
extern char wintrust_export_anchor_30 __asm__("CryptSIPRemoveSignedDataMsg");
extern char wintrust_export_anchor_31 __asm__("CryptSIPVerifyIndirectData");
extern char wintrust_export_anchor_32 __asm__("DllRegisterServer");
extern char wintrust_export_anchor_33 __asm__("DllUnregisterServer");
extern char wintrust_export_anchor_34 __asm__("DriverCleanupPolicy");
extern char wintrust_export_anchor_35 __asm__("DriverFinalPolicy");
extern char wintrust_export_anchor_36 __asm__("DriverInitializePolicy");
extern char wintrust_export_anchor_37 __asm__("FindCertsByIssuer");
extern char wintrust_export_anchor_38 __asm__("GenericChainCertificateTrust");
extern char wintrust_export_anchor_39 __asm__("GenericChainFinalProv");
extern char wintrust_export_anchor_40 __asm__("HTTPSCertificateTrust");
extern char wintrust_export_anchor_41 __asm__("HTTPSFinalProv");
extern char wintrust_export_anchor_42 __asm__("IsCatalogFile");
extern char wintrust_export_anchor_43 __asm__("OpenPersonalTrustDBDialog");
extern char wintrust_export_anchor_44 __asm__("SoftpubAuthenticode");
extern char wintrust_export_anchor_45 __asm__("SoftpubCheckCert");
extern char wintrust_export_anchor_46 __asm__("SoftpubCleanup");
extern char wintrust_export_anchor_47 __asm__("SoftpubDefCertInit");
extern char wintrust_export_anchor_48 __asm__("SoftpubDllRegisterServer");
extern char wintrust_export_anchor_49 __asm__("SoftpubDllUnregisterServer");
extern char wintrust_export_anchor_50 __asm__("SoftpubInitialize");
extern char wintrust_export_anchor_51 __asm__("SoftpubLoadMessage");
extern char wintrust_export_anchor_52 __asm__("SoftpubLoadSignature");
extern char wintrust_export_anchor_53 __asm__("TrustIsCertificateSelfSigned");
extern char wintrust_export_anchor_54 __asm__("WTHelperCertCheckValidSignature");
extern char wintrust_export_anchor_55 __asm__("WTHelperGetFileHandle");
extern char wintrust_export_anchor_56 __asm__("WTHelperGetFileName");
extern char wintrust_export_anchor_57 __asm__("WTHelperGetKnownUsages");
extern char wintrust_export_anchor_58 __asm__("WTHelperGetProvCertFromChain");
extern char wintrust_export_anchor_59 __asm__("WTHelperGetProvPrivateDataFromChain");
extern char wintrust_export_anchor_60 __asm__("WTHelperGetProvSignerFromChain");
extern char wintrust_export_anchor_61 __asm__("WTHelperProvDataFromStateData");
extern char wintrust_export_anchor_62 __asm__("WVTAsn1CatMemberInfoDecode");
extern char wintrust_export_anchor_63 __asm__("WVTAsn1CatMemberInfoEncode");
extern char wintrust_export_anchor_64 __asm__("WVTAsn1CatNameValueDecode");
extern char wintrust_export_anchor_65 __asm__("WVTAsn1CatNameValueEncode");
extern char wintrust_export_anchor_66 __asm__("WVTAsn1SpcFinancialCriteriaInfoDecode");
extern char wintrust_export_anchor_67 __asm__("WVTAsn1SpcFinancialCriteriaInfoEncode");
extern char wintrust_export_anchor_68 __asm__("WVTAsn1SpcIndirectDataContentDecode");
extern char wintrust_export_anchor_69 __asm__("WVTAsn1SpcIndirectDataContentEncode");
extern char wintrust_export_anchor_70 __asm__("WVTAsn1SpcLinkDecode");
extern char wintrust_export_anchor_71 __asm__("WVTAsn1SpcLinkEncode");
extern char wintrust_export_anchor_72 __asm__("WVTAsn1SpcPeImageDataDecode");
extern char wintrust_export_anchor_73 __asm__("WVTAsn1SpcPeImageDataEncode");
extern char wintrust_export_anchor_74 __asm__("WVTAsn1SpcSpOpusInfoDecode");
extern char wintrust_export_anchor_75 __asm__("WVTAsn1SpcSpOpusInfoEncode");
extern char wintrust_export_anchor_76 __asm__("WinVerifyTrust");
extern char wintrust_export_anchor_77 __asm__("WinVerifyTrustEx");
extern char wintrust_export_anchor_78 __asm__("WintrustAddActionID");
extern char wintrust_export_anchor_79 __asm__("WintrustAddDefaultForUsage");
extern char wintrust_export_anchor_80 __asm__("WintrustCertificateTrust");
extern char wintrust_export_anchor_81 __asm__("WintrustGetRegPolicyFlags");
extern char wintrust_export_anchor_82 __asm__("WintrustLoadFunctionPointers");
extern char wintrust_export_anchor_83 __asm__("WintrustRemoveActionID");
extern char wintrust_export_anchor_84 __asm__("WintrustSetRegPolicyFlags");
extern char wintrust_export_anchor_85 __asm__("mscat32DllRegisterServer");
extern char wintrust_export_anchor_86 __asm__("mscat32DllUnregisterServer");
extern char wintrust_export_anchor_87 __asm__("mssip32DllRegisterServer");
extern char wintrust_export_anchor_88 __asm__("mssip32DllUnregisterServer");
__attribute__((used)) static const void *const wintrust_export_anchors[] = {
    &wintrust_export_anchor_0,
    &wintrust_export_anchor_1,
    &wintrust_export_anchor_2,
    &wintrust_export_anchor_3,
    &wintrust_export_anchor_4,
    &wintrust_export_anchor_5,
    &wintrust_export_anchor_6,
    &wintrust_export_anchor_7,
    &wintrust_export_anchor_8,
    &wintrust_export_anchor_9,
    &wintrust_export_anchor_10,
    &wintrust_export_anchor_11,
    &wintrust_export_anchor_12,
    &wintrust_export_anchor_13,
    &wintrust_export_anchor_14,
    &wintrust_export_anchor_15,
    &wintrust_export_anchor_16,
    &wintrust_export_anchor_17,
    &wintrust_export_anchor_18,
    &wintrust_export_anchor_19,
    &wintrust_export_anchor_20,
    &wintrust_export_anchor_21,
    &wintrust_export_anchor_22,
    &wintrust_export_anchor_23,
    &wintrust_export_anchor_24,
    &wintrust_export_anchor_25,
    &wintrust_export_anchor_26,
    &wintrust_export_anchor_27,
    &wintrust_export_anchor_28,
    &wintrust_export_anchor_29,
    &wintrust_export_anchor_30,
    &wintrust_export_anchor_31,
    &wintrust_export_anchor_32,
    &wintrust_export_anchor_33,
    &wintrust_export_anchor_34,
    &wintrust_export_anchor_35,
    &wintrust_export_anchor_36,
    &wintrust_export_anchor_37,
    &wintrust_export_anchor_38,
    &wintrust_export_anchor_39,
    &wintrust_export_anchor_40,
    &wintrust_export_anchor_41,
    &wintrust_export_anchor_42,
    &wintrust_export_anchor_43,
    &wintrust_export_anchor_44,
    &wintrust_export_anchor_45,
    &wintrust_export_anchor_46,
    &wintrust_export_anchor_47,
    &wintrust_export_anchor_48,
    &wintrust_export_anchor_49,
    &wintrust_export_anchor_50,
    &wintrust_export_anchor_51,
    &wintrust_export_anchor_52,
    &wintrust_export_anchor_53,
    &wintrust_export_anchor_54,
    &wintrust_export_anchor_55,
    &wintrust_export_anchor_56,
    &wintrust_export_anchor_57,
    &wintrust_export_anchor_58,
    &wintrust_export_anchor_59,
    &wintrust_export_anchor_60,
    &wintrust_export_anchor_61,
    &wintrust_export_anchor_62,
    &wintrust_export_anchor_63,
    &wintrust_export_anchor_64,
    &wintrust_export_anchor_65,
    &wintrust_export_anchor_66,
    &wintrust_export_anchor_67,
    &wintrust_export_anchor_68,
    &wintrust_export_anchor_69,
    &wintrust_export_anchor_70,
    &wintrust_export_anchor_71,
    &wintrust_export_anchor_72,
    &wintrust_export_anchor_73,
    &wintrust_export_anchor_74,
    &wintrust_export_anchor_75,
    &wintrust_export_anchor_76,
    &wintrust_export_anchor_77,
    &wintrust_export_anchor_78,
    &wintrust_export_anchor_79,
    &wintrust_export_anchor_80,
    &wintrust_export_anchor_81,
    &wintrust_export_anchor_82,
    &wintrust_export_anchor_83,
    &wintrust_export_anchor_84,
    &wintrust_export_anchor_85,
    &wintrust_export_anchor_86,
    &wintrust_export_anchor_87,
    &wintrust_export_anchor_88,
    0,
};
#elif defined(__aarch64__)
extern char wintrust_export_anchor_0 __asm__("CryptCATAdminAcquireContext");
extern char wintrust_export_anchor_1 __asm__("CryptCATAdminAcquireContext2");
extern char wintrust_export_anchor_2 __asm__("CryptCATAdminAddCatalog");
extern char wintrust_export_anchor_3 __asm__("CryptCATAdminCalcHashFromFileHandle");
extern char wintrust_export_anchor_4 __asm__("CryptCATAdminCalcHashFromFileHandle2");
extern char wintrust_export_anchor_5 __asm__("CryptCATAdminEnumCatalogFromHash");
extern char wintrust_export_anchor_6 __asm__("CryptCATAdminReleaseCatalogContext");
extern char wintrust_export_anchor_7 __asm__("CryptCATAdminReleaseContext");
extern char wintrust_export_anchor_8 __asm__("CryptCATAdminRemoveCatalog");
extern char wintrust_export_anchor_9 __asm__("CryptCATAdminResolveCatalogPath");
extern char wintrust_export_anchor_10 __asm__("CryptCATCDFClose");
extern char wintrust_export_anchor_11 __asm__("CryptCATCDFEnumCatAttributes");
extern char wintrust_export_anchor_12 __asm__("CryptCATCDFEnumMembersByCDFTagEx");
extern char wintrust_export_anchor_13 __asm__("CryptCATCDFOpen");
extern char wintrust_export_anchor_14 __asm__("CryptCATCatalogInfoFromContext");
extern char wintrust_export_anchor_15 __asm__("CryptCATClose");
extern char wintrust_export_anchor_16 __asm__("CryptCATEnumerateAttr");
extern char wintrust_export_anchor_17 __asm__("CryptCATEnumerateCatAttr");
extern char wintrust_export_anchor_18 __asm__("CryptCATEnumerateMember");
extern char wintrust_export_anchor_19 __asm__("CryptCATGetAttrInfo");
extern char wintrust_export_anchor_20 __asm__("CryptCATGetCatAttrInfo");
extern char wintrust_export_anchor_21 __asm__("CryptCATGetMemberInfo");
extern char wintrust_export_anchor_22 __asm__("CryptCATOpen");
extern char wintrust_export_anchor_23 __asm__("CryptCATPersistStore");
extern char wintrust_export_anchor_24 __asm__("CryptCATPutAttrInfo");
extern char wintrust_export_anchor_25 __asm__("CryptCATPutCatAttrInfo");
extern char wintrust_export_anchor_26 __asm__("CryptCATPutMemberInfo");
extern char wintrust_export_anchor_27 __asm__("CryptSIPCreateIndirectData");
extern char wintrust_export_anchor_28 __asm__("CryptSIPGetSignedDataMsg");
extern char wintrust_export_anchor_29 __asm__("CryptSIPPutSignedDataMsg");
extern char wintrust_export_anchor_30 __asm__("CryptSIPRemoveSignedDataMsg");
extern char wintrust_export_anchor_31 __asm__("CryptSIPVerifyIndirectData");
extern char wintrust_export_anchor_32 __asm__("DllRegisterServer");
extern char wintrust_export_anchor_33 __asm__("DllUnregisterServer");
extern char wintrust_export_anchor_34 __asm__("DriverCleanupPolicy");
extern char wintrust_export_anchor_35 __asm__("DriverFinalPolicy");
extern char wintrust_export_anchor_36 __asm__("DriverInitializePolicy");
extern char wintrust_export_anchor_37 __asm__("FindCertsByIssuer");
extern char wintrust_export_anchor_38 __asm__("GenericChainCertificateTrust");
extern char wintrust_export_anchor_39 __asm__("GenericChainFinalProv");
extern char wintrust_export_anchor_40 __asm__("HTTPSCertificateTrust");
extern char wintrust_export_anchor_41 __asm__("HTTPSFinalProv");
extern char wintrust_export_anchor_42 __asm__("IsCatalogFile");
extern char wintrust_export_anchor_43 __asm__("OpenPersonalTrustDBDialog");
extern char wintrust_export_anchor_44 __asm__("SoftpubAuthenticode");
extern char wintrust_export_anchor_45 __asm__("SoftpubCheckCert");
extern char wintrust_export_anchor_46 __asm__("SoftpubCleanup");
extern char wintrust_export_anchor_47 __asm__("SoftpubDefCertInit");
extern char wintrust_export_anchor_48 __asm__("SoftpubDllRegisterServer");
extern char wintrust_export_anchor_49 __asm__("SoftpubDllUnregisterServer");
extern char wintrust_export_anchor_50 __asm__("SoftpubInitialize");
extern char wintrust_export_anchor_51 __asm__("SoftpubLoadMessage");
extern char wintrust_export_anchor_52 __asm__("SoftpubLoadSignature");
extern char wintrust_export_anchor_53 __asm__("TrustIsCertificateSelfSigned");
extern char wintrust_export_anchor_54 __asm__("WTHelperCertCheckValidSignature");
extern char wintrust_export_anchor_55 __asm__("WTHelperGetFileHandle");
extern char wintrust_export_anchor_56 __asm__("WTHelperGetFileName");
extern char wintrust_export_anchor_57 __asm__("WTHelperGetKnownUsages");
extern char wintrust_export_anchor_58 __asm__("WTHelperGetProvCertFromChain");
extern char wintrust_export_anchor_59 __asm__("WTHelperGetProvPrivateDataFromChain");
extern char wintrust_export_anchor_60 __asm__("WTHelperGetProvSignerFromChain");
extern char wintrust_export_anchor_61 __asm__("WTHelperProvDataFromStateData");
extern char wintrust_export_anchor_62 __asm__("WVTAsn1CatMemberInfoDecode");
extern char wintrust_export_anchor_63 __asm__("WVTAsn1CatMemberInfoEncode");
extern char wintrust_export_anchor_64 __asm__("WVTAsn1CatNameValueDecode");
extern char wintrust_export_anchor_65 __asm__("WVTAsn1CatNameValueEncode");
extern char wintrust_export_anchor_66 __asm__("WVTAsn1SpcFinancialCriteriaInfoDecode");
extern char wintrust_export_anchor_67 __asm__("WVTAsn1SpcFinancialCriteriaInfoEncode");
extern char wintrust_export_anchor_68 __asm__("WVTAsn1SpcIndirectDataContentDecode");
extern char wintrust_export_anchor_69 __asm__("WVTAsn1SpcIndirectDataContentEncode");
extern char wintrust_export_anchor_70 __asm__("WVTAsn1SpcLinkDecode");
extern char wintrust_export_anchor_71 __asm__("WVTAsn1SpcLinkEncode");
extern char wintrust_export_anchor_72 __asm__("WVTAsn1SpcPeImageDataDecode");
extern char wintrust_export_anchor_73 __asm__("WVTAsn1SpcPeImageDataEncode");
extern char wintrust_export_anchor_74 __asm__("WVTAsn1SpcSpOpusInfoDecode");
extern char wintrust_export_anchor_75 __asm__("WVTAsn1SpcSpOpusInfoEncode");
extern char wintrust_export_anchor_76 __asm__("WinVerifyTrust");
extern char wintrust_export_anchor_77 __asm__("WinVerifyTrustEx");
extern char wintrust_export_anchor_78 __asm__("WintrustAddActionID");
extern char wintrust_export_anchor_79 __asm__("WintrustAddDefaultForUsage");
extern char wintrust_export_anchor_80 __asm__("WintrustCertificateTrust");
extern char wintrust_export_anchor_81 __asm__("WintrustGetRegPolicyFlags");
extern char wintrust_export_anchor_82 __asm__("WintrustLoadFunctionPointers");
extern char wintrust_export_anchor_83 __asm__("WintrustRemoveActionID");
extern char wintrust_export_anchor_84 __asm__("WintrustSetRegPolicyFlags");
extern char wintrust_export_anchor_85 __asm__("mscat32DllRegisterServer");
extern char wintrust_export_anchor_86 __asm__("mscat32DllUnregisterServer");
extern char wintrust_export_anchor_87 __asm__("mssip32DllRegisterServer");
extern char wintrust_export_anchor_88 __asm__("mssip32DllUnregisterServer");
__attribute__((used)) static const void *const wintrust_export_anchors[] = {
    &wintrust_export_anchor_0,
    &wintrust_export_anchor_1,
    &wintrust_export_anchor_2,
    &wintrust_export_anchor_3,
    &wintrust_export_anchor_4,
    &wintrust_export_anchor_5,
    &wintrust_export_anchor_6,
    &wintrust_export_anchor_7,
    &wintrust_export_anchor_8,
    &wintrust_export_anchor_9,
    &wintrust_export_anchor_10,
    &wintrust_export_anchor_11,
    &wintrust_export_anchor_12,
    &wintrust_export_anchor_13,
    &wintrust_export_anchor_14,
    &wintrust_export_anchor_15,
    &wintrust_export_anchor_16,
    &wintrust_export_anchor_17,
    &wintrust_export_anchor_18,
    &wintrust_export_anchor_19,
    &wintrust_export_anchor_20,
    &wintrust_export_anchor_21,
    &wintrust_export_anchor_22,
    &wintrust_export_anchor_23,
    &wintrust_export_anchor_24,
    &wintrust_export_anchor_25,
    &wintrust_export_anchor_26,
    &wintrust_export_anchor_27,
    &wintrust_export_anchor_28,
    &wintrust_export_anchor_29,
    &wintrust_export_anchor_30,
    &wintrust_export_anchor_31,
    &wintrust_export_anchor_32,
    &wintrust_export_anchor_33,
    &wintrust_export_anchor_34,
    &wintrust_export_anchor_35,
    &wintrust_export_anchor_36,
    &wintrust_export_anchor_37,
    &wintrust_export_anchor_38,
    &wintrust_export_anchor_39,
    &wintrust_export_anchor_40,
    &wintrust_export_anchor_41,
    &wintrust_export_anchor_42,
    &wintrust_export_anchor_43,
    &wintrust_export_anchor_44,
    &wintrust_export_anchor_45,
    &wintrust_export_anchor_46,
    &wintrust_export_anchor_47,
    &wintrust_export_anchor_48,
    &wintrust_export_anchor_49,
    &wintrust_export_anchor_50,
    &wintrust_export_anchor_51,
    &wintrust_export_anchor_52,
    &wintrust_export_anchor_53,
    &wintrust_export_anchor_54,
    &wintrust_export_anchor_55,
    &wintrust_export_anchor_56,
    &wintrust_export_anchor_57,
    &wintrust_export_anchor_58,
    &wintrust_export_anchor_59,
    &wintrust_export_anchor_60,
    &wintrust_export_anchor_61,
    &wintrust_export_anchor_62,
    &wintrust_export_anchor_63,
    &wintrust_export_anchor_64,
    &wintrust_export_anchor_65,
    &wintrust_export_anchor_66,
    &wintrust_export_anchor_67,
    &wintrust_export_anchor_68,
    &wintrust_export_anchor_69,
    &wintrust_export_anchor_70,
    &wintrust_export_anchor_71,
    &wintrust_export_anchor_72,
    &wintrust_export_anchor_73,
    &wintrust_export_anchor_74,
    &wintrust_export_anchor_75,
    &wintrust_export_anchor_76,
    &wintrust_export_anchor_77,
    &wintrust_export_anchor_78,
    &wintrust_export_anchor_79,
    &wintrust_export_anchor_80,
    &wintrust_export_anchor_81,
    &wintrust_export_anchor_82,
    &wintrust_export_anchor_83,
    &wintrust_export_anchor_84,
    &wintrust_export_anchor_85,
    &wintrust_export_anchor_86,
    &wintrust_export_anchor_87,
    &wintrust_export_anchor_88,
    0,
};
#endif
