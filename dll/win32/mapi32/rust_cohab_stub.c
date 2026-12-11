/* mapi32 is Rust (sdk/lib/rust/mapi32-rust); a CMake target needs one TU. */
typedef int mapi32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char mapi32_export_anchor_0 __asm__("_CbOfEncoded@4");
extern char mapi32_export_anchor_1 __asm__("_CreateIProp@24");
extern char mapi32_export_anchor_2 __asm__("_DeinitMapiUtil@0");
extern char mapi32_export_anchor_3 __asm__("_DllCanUnloadNow@0");
extern char mapi32_export_anchor_4 __asm__("_DllGetClassObject@12");
extern char mapi32_export_anchor_5 __asm__("_FBadColumnSet@4");
extern char mapi32_export_anchor_6 __asm__("_FBadEntryList@4");
extern char mapi32_export_anchor_7 __asm__("_FBadProp@4");
extern char mapi32_export_anchor_8 __asm__("_FBadPropTag@4");
extern char mapi32_export_anchor_9 __asm__("_FBadRglpszA@8");
extern char mapi32_export_anchor_10 __asm__("_FBadRglpszW@8");
extern char mapi32_export_anchor_11 __asm__("_FBadRow@4");
extern char mapi32_export_anchor_12 __asm__("_FBadRowSet@4");
extern char mapi32_export_anchor_13 __asm__("_FBinFromHex@8");
extern char mapi32_export_anchor_14 __asm__("_FEqualNames@8");
extern char mapi32_export_anchor_15 __asm__("_FGetComponentPath@20");
extern char mapi32_export_anchor_16 __asm__("_FPropCompareProp@12");
extern char mapi32_export_anchor_17 __asm__("_FPropContainsProp@12");
extern char mapi32_export_anchor_18 __asm__("_FPropExists@8");
extern char mapi32_export_anchor_19 __asm__("_FixMAPI@0");
extern char mapi32_export_anchor_20 __asm__("_FreePadrlist@4");
extern char mapi32_export_anchor_21 __asm__("_FreeProws@4");
extern char mapi32_export_anchor_22 __asm__("_GetOutlookVersion@0");
extern char mapi32_export_anchor_23 __asm__("_GetTnefStreamCodepage@12");
extern char mapi32_export_anchor_24 __asm__("_HexFromBin@12");
extern char mapi32_export_anchor_25 __asm__("_HrDispatchNotifications@4");
extern char mapi32_export_anchor_26 __asm__("_HrGetOmiProvidersFlags@8");
extern char mapi32_export_anchor_27 __asm__("_HrGetOneProp@12");
extern char mapi32_export_anchor_28 __asm__("_HrQueryAllRows@24");
extern char mapi32_export_anchor_29 __asm__("_HrSetOmiProvidersFlagsInvalid@4");
extern char mapi32_export_anchor_30 __asm__("_HrSetOneProp@8");
extern char mapi32_export_anchor_31 __asm__("_HrThisThreadAdviseSink@8");
extern char mapi32_export_anchor_32 __asm__("_IsBadBoundedStringPtr@8");
extern char mapi32_export_anchor_33 __asm__("_LPropCompareProp@8");
extern char mapi32_export_anchor_34 __asm__("_LpValFindProp@12");
extern char mapi32_export_anchor_35 __asm__("_MAPI32_FtAddFt@16");
extern char mapi32_export_anchor_36 __asm__("_MAPI32_FtMulDw@12");
extern char mapi32_export_anchor_37 __asm__("_MAPI32_FtMulDwDw@8");
extern char mapi32_export_anchor_38 __asm__("_MAPI32_FtNegFt@8");
extern char mapi32_export_anchor_39 __asm__("_MAPI32_FtSubFt@16");
extern char mapi32_export_anchor_40 __asm__("_MAPIAddress@44");
extern char mapi32_export_anchor_41 __asm__("_MAPIAdminProfiles@8");
extern char mapi32_export_anchor_42 __asm__("_MAPIAllocateBuffer@8");
extern char mapi32_export_anchor_43 __asm__("_MAPIAllocateMore@12");
extern char mapi32_export_anchor_44 __asm__("_MAPIDeleteMail@20");
extern char mapi32_export_anchor_45 __asm__("_MAPIDetails@20");
extern char mapi32_export_anchor_46 __asm__("_MAPIFindNext@28");
extern char mapi32_export_anchor_47 __asm__("_MAPIFreeBuffer@4");
extern char mapi32_export_anchor_48 __asm__("_MAPIGetDefaultMalloc@0");
extern char mapi32_export_anchor_49 __asm__("_MAPIInitialize@4");
extern char mapi32_export_anchor_50 __asm__("_MAPILogoff@16");
extern char mapi32_export_anchor_51 __asm__("_MAPILogon@24");
extern char mapi32_export_anchor_52 __asm__("_MAPILogonEx@20");
extern char mapi32_export_anchor_53 __asm__("_MAPIOpenFormMgr@8");
extern char mapi32_export_anchor_54 __asm__("_MAPIOpenLocalFormContainer@4");
extern char mapi32_export_anchor_55 __asm__("_MAPIReadMail@24");
extern char mapi32_export_anchor_56 __asm__("_MAPIResolveName@24");
extern char mapi32_export_anchor_57 __asm__("_MAPISaveMail@24");
extern char mapi32_export_anchor_58 __asm__("_MAPISendDocuments@20");
extern char mapi32_export_anchor_59 __asm__("_MAPISendMail@20");
extern char mapi32_export_anchor_60 __asm__("_MAPISendMailW@20");
extern char mapi32_export_anchor_61 __asm__("_MAPIUninitialize@0");
extern char mapi32_export_anchor_62 __asm__("_MNLS_CompareStringW@12");
extern char mapi32_export_anchor_63 __asm__("_MNLS_lstrcmpW@8");
extern char mapi32_export_anchor_64 __asm__("_MNLS_lstrcpyW@8");
extern char mapi32_export_anchor_65 __asm__("_MNLS_lstrlenW@4");
extern char mapi32_export_anchor_66 __asm__("_OpenStreamOnFile@24");
extern char mapi32_export_anchor_67 __asm__("_OpenTnefStream@28");
extern char mapi32_export_anchor_68 __asm__("_OpenTnefStreamEx@32");
extern char mapi32_export_anchor_69 __asm__("_PpropFindProp@12");
extern char mapi32_export_anchor_70 __asm__("_PropCopyMore@16");
extern char mapi32_export_anchor_71 __asm__("_RTFSync@12");
extern char mapi32_export_anchor_72 __asm__("_ScCopyProps@16");
extern char mapi32_export_anchor_73 __asm__("_ScCountProps@12");
extern char mapi32_export_anchor_74 __asm__("_ScDupPropset@16");
extern char mapi32_export_anchor_75 __asm__("_ScInitMapiUtil@4");
extern char mapi32_export_anchor_76 __asm__("_ScRelocProps@20");
extern char mapi32_export_anchor_77 __asm__("_SwapPlong@8");
extern char mapi32_export_anchor_78 __asm__("_SwapPword@8");
extern char mapi32_export_anchor_79 __asm__("_UFromSz@4");
extern char mapi32_export_anchor_80 __asm__("_UlAddRef@4");
extern char mapi32_export_anchor_81 __asm__("_UlFromSzHex@4");
extern char mapi32_export_anchor_82 __asm__("_UlPropSize@4");
extern char mapi32_export_anchor_83 __asm__("_UlRelease@4");
extern char mapi32_export_anchor_84 __asm__("_WrapCompressedRTFStream@12");
extern char mapi32_export_anchor_85 __asm__("_WrapProgress@20");
extern char mapi32_export_anchor_86 __asm__("_cmc_query_configuration@16");
__attribute__((used)) static const void *const mapi32_export_anchors[] = {
    &mapi32_export_anchor_0,
    &mapi32_export_anchor_1,
    &mapi32_export_anchor_2,
    &mapi32_export_anchor_3,
    &mapi32_export_anchor_4,
    &mapi32_export_anchor_5,
    &mapi32_export_anchor_6,
    &mapi32_export_anchor_7,
    &mapi32_export_anchor_8,
    &mapi32_export_anchor_9,
    &mapi32_export_anchor_10,
    &mapi32_export_anchor_11,
    &mapi32_export_anchor_12,
    &mapi32_export_anchor_13,
    &mapi32_export_anchor_14,
    &mapi32_export_anchor_15,
    &mapi32_export_anchor_16,
    &mapi32_export_anchor_17,
    &mapi32_export_anchor_18,
    &mapi32_export_anchor_19,
    &mapi32_export_anchor_20,
    &mapi32_export_anchor_21,
    &mapi32_export_anchor_22,
    &mapi32_export_anchor_23,
    &mapi32_export_anchor_24,
    &mapi32_export_anchor_25,
    &mapi32_export_anchor_26,
    &mapi32_export_anchor_27,
    &mapi32_export_anchor_28,
    &mapi32_export_anchor_29,
    &mapi32_export_anchor_30,
    &mapi32_export_anchor_31,
    &mapi32_export_anchor_32,
    &mapi32_export_anchor_33,
    &mapi32_export_anchor_34,
    &mapi32_export_anchor_35,
    &mapi32_export_anchor_36,
    &mapi32_export_anchor_37,
    &mapi32_export_anchor_38,
    &mapi32_export_anchor_39,
    &mapi32_export_anchor_40,
    &mapi32_export_anchor_41,
    &mapi32_export_anchor_42,
    &mapi32_export_anchor_43,
    &mapi32_export_anchor_44,
    &mapi32_export_anchor_45,
    &mapi32_export_anchor_46,
    &mapi32_export_anchor_47,
    &mapi32_export_anchor_48,
    &mapi32_export_anchor_49,
    &mapi32_export_anchor_50,
    &mapi32_export_anchor_51,
    &mapi32_export_anchor_52,
    &mapi32_export_anchor_53,
    &mapi32_export_anchor_54,
    &mapi32_export_anchor_55,
    &mapi32_export_anchor_56,
    &mapi32_export_anchor_57,
    &mapi32_export_anchor_58,
    &mapi32_export_anchor_59,
    &mapi32_export_anchor_60,
    &mapi32_export_anchor_61,
    &mapi32_export_anchor_62,
    &mapi32_export_anchor_63,
    &mapi32_export_anchor_64,
    &mapi32_export_anchor_65,
    &mapi32_export_anchor_66,
    &mapi32_export_anchor_67,
    &mapi32_export_anchor_68,
    &mapi32_export_anchor_69,
    &mapi32_export_anchor_70,
    &mapi32_export_anchor_71,
    &mapi32_export_anchor_72,
    &mapi32_export_anchor_73,
    &mapi32_export_anchor_74,
    &mapi32_export_anchor_75,
    &mapi32_export_anchor_76,
    &mapi32_export_anchor_77,
    &mapi32_export_anchor_78,
    &mapi32_export_anchor_79,
    &mapi32_export_anchor_80,
    &mapi32_export_anchor_81,
    &mapi32_export_anchor_82,
    &mapi32_export_anchor_83,
    &mapi32_export_anchor_84,
    &mapi32_export_anchor_85,
    &mapi32_export_anchor_86,
    0,
};
#elif defined(__x86_64__)
extern char mapi32_export_anchor_0 __asm__("CbOfEncoded");
extern char mapi32_export_anchor_1 __asm__("CreateIProp");
extern char mapi32_export_anchor_2 __asm__("DeinitMapiUtil");
extern char mapi32_export_anchor_3 __asm__("DllCanUnloadNow");
extern char mapi32_export_anchor_4 __asm__("DllGetClassObject");
extern char mapi32_export_anchor_5 __asm__("FBadColumnSet");
extern char mapi32_export_anchor_6 __asm__("FBadEntryList");
extern char mapi32_export_anchor_7 __asm__("FBadProp");
extern char mapi32_export_anchor_8 __asm__("FBadPropTag");
extern char mapi32_export_anchor_9 __asm__("FBadRglpszA");
extern char mapi32_export_anchor_10 __asm__("FBadRglpszW");
extern char mapi32_export_anchor_11 __asm__("FBadRow");
extern char mapi32_export_anchor_12 __asm__("FBadRowSet");
extern char mapi32_export_anchor_13 __asm__("FBinFromHex");
extern char mapi32_export_anchor_14 __asm__("FEqualNames");
extern char mapi32_export_anchor_15 __asm__("FGetComponentPath");
extern char mapi32_export_anchor_16 __asm__("FPropCompareProp");
extern char mapi32_export_anchor_17 __asm__("FPropContainsProp");
extern char mapi32_export_anchor_18 __asm__("FPropExists");
extern char mapi32_export_anchor_19 __asm__("FixMAPI");
extern char mapi32_export_anchor_20 __asm__("FreePadrlist");
extern char mapi32_export_anchor_21 __asm__("FreeProws");
extern char mapi32_export_anchor_22 __asm__("GetOutlookVersion");
extern char mapi32_export_anchor_23 __asm__("GetTnefStreamCodepage");
extern char mapi32_export_anchor_24 __asm__("HexFromBin");
extern char mapi32_export_anchor_25 __asm__("HrDispatchNotifications");
extern char mapi32_export_anchor_26 __asm__("HrGetOmiProvidersFlags");
extern char mapi32_export_anchor_27 __asm__("HrGetOneProp");
extern char mapi32_export_anchor_28 __asm__("HrQueryAllRows");
extern char mapi32_export_anchor_29 __asm__("HrSetOmiProvidersFlagsInvalid");
extern char mapi32_export_anchor_30 __asm__("HrSetOneProp");
extern char mapi32_export_anchor_31 __asm__("HrThisThreadAdviseSink");
extern char mapi32_export_anchor_32 __asm__("IsBadBoundedStringPtr");
extern char mapi32_export_anchor_33 __asm__("LPropCompareProp");
extern char mapi32_export_anchor_34 __asm__("LpValFindProp");
extern char mapi32_export_anchor_35 __asm__("MAPI32_FtAddFt");
extern char mapi32_export_anchor_36 __asm__("MAPI32_FtMulDw");
extern char mapi32_export_anchor_37 __asm__("MAPI32_FtMulDwDw");
extern char mapi32_export_anchor_38 __asm__("MAPI32_FtNegFt");
extern char mapi32_export_anchor_39 __asm__("MAPI32_FtSubFt");
extern char mapi32_export_anchor_40 __asm__("MAPIAddress");
extern char mapi32_export_anchor_41 __asm__("MAPIAdminProfiles");
extern char mapi32_export_anchor_42 __asm__("MAPIAllocateBuffer");
extern char mapi32_export_anchor_43 __asm__("MAPIAllocateMore");
extern char mapi32_export_anchor_44 __asm__("MAPIDeleteMail");
extern char mapi32_export_anchor_45 __asm__("MAPIDetails");
extern char mapi32_export_anchor_46 __asm__("MAPIFindNext");
extern char mapi32_export_anchor_47 __asm__("MAPIFreeBuffer");
extern char mapi32_export_anchor_48 __asm__("MAPIGetDefaultMalloc");
extern char mapi32_export_anchor_49 __asm__("MAPIInitialize");
extern char mapi32_export_anchor_50 __asm__("MAPILogoff");
extern char mapi32_export_anchor_51 __asm__("MAPILogon");
extern char mapi32_export_anchor_52 __asm__("MAPILogonEx");
extern char mapi32_export_anchor_53 __asm__("MAPIOpenFormMgr");
extern char mapi32_export_anchor_54 __asm__("MAPIOpenLocalFormContainer");
extern char mapi32_export_anchor_55 __asm__("MAPIReadMail");
extern char mapi32_export_anchor_56 __asm__("MAPIResolveName");
extern char mapi32_export_anchor_57 __asm__("MAPISaveMail");
extern char mapi32_export_anchor_58 __asm__("MAPISendDocuments");
extern char mapi32_export_anchor_59 __asm__("MAPISendMail");
extern char mapi32_export_anchor_60 __asm__("MAPISendMailW");
extern char mapi32_export_anchor_61 __asm__("MAPIUninitialize");
extern char mapi32_export_anchor_62 __asm__("MNLS_CompareStringW");
extern char mapi32_export_anchor_63 __asm__("MNLS_lstrcmpW");
extern char mapi32_export_anchor_64 __asm__("MNLS_lstrcpyW");
extern char mapi32_export_anchor_65 __asm__("MNLS_lstrlenW");
extern char mapi32_export_anchor_66 __asm__("OpenStreamOnFile");
extern char mapi32_export_anchor_67 __asm__("OpenTnefStream");
extern char mapi32_export_anchor_68 __asm__("OpenTnefStreamEx");
extern char mapi32_export_anchor_69 __asm__("PpropFindProp");
extern char mapi32_export_anchor_70 __asm__("PropCopyMore");
extern char mapi32_export_anchor_71 __asm__("RTFSync");
extern char mapi32_export_anchor_72 __asm__("ScCopyProps");
extern char mapi32_export_anchor_73 __asm__("ScCountProps");
extern char mapi32_export_anchor_74 __asm__("ScDupPropset");
extern char mapi32_export_anchor_75 __asm__("ScInitMapiUtil");
extern char mapi32_export_anchor_76 __asm__("ScRelocProps");
extern char mapi32_export_anchor_77 __asm__("SwapPlong");
extern char mapi32_export_anchor_78 __asm__("SwapPword");
extern char mapi32_export_anchor_79 __asm__("UFromSz");
extern char mapi32_export_anchor_80 __asm__("UlAddRef");
extern char mapi32_export_anchor_81 __asm__("UlFromSzHex");
extern char mapi32_export_anchor_82 __asm__("UlPropSize");
extern char mapi32_export_anchor_83 __asm__("UlRelease");
extern char mapi32_export_anchor_84 __asm__("WrapCompressedRTFStream");
extern char mapi32_export_anchor_85 __asm__("WrapProgress");
extern char mapi32_export_anchor_86 __asm__("cmc_query_configuration");
__attribute__((used)) static const void *const mapi32_export_anchors[] = {
    &mapi32_export_anchor_0,
    &mapi32_export_anchor_1,
    &mapi32_export_anchor_2,
    &mapi32_export_anchor_3,
    &mapi32_export_anchor_4,
    &mapi32_export_anchor_5,
    &mapi32_export_anchor_6,
    &mapi32_export_anchor_7,
    &mapi32_export_anchor_8,
    &mapi32_export_anchor_9,
    &mapi32_export_anchor_10,
    &mapi32_export_anchor_11,
    &mapi32_export_anchor_12,
    &mapi32_export_anchor_13,
    &mapi32_export_anchor_14,
    &mapi32_export_anchor_15,
    &mapi32_export_anchor_16,
    &mapi32_export_anchor_17,
    &mapi32_export_anchor_18,
    &mapi32_export_anchor_19,
    &mapi32_export_anchor_20,
    &mapi32_export_anchor_21,
    &mapi32_export_anchor_22,
    &mapi32_export_anchor_23,
    &mapi32_export_anchor_24,
    &mapi32_export_anchor_25,
    &mapi32_export_anchor_26,
    &mapi32_export_anchor_27,
    &mapi32_export_anchor_28,
    &mapi32_export_anchor_29,
    &mapi32_export_anchor_30,
    &mapi32_export_anchor_31,
    &mapi32_export_anchor_32,
    &mapi32_export_anchor_33,
    &mapi32_export_anchor_34,
    &mapi32_export_anchor_35,
    &mapi32_export_anchor_36,
    &mapi32_export_anchor_37,
    &mapi32_export_anchor_38,
    &mapi32_export_anchor_39,
    &mapi32_export_anchor_40,
    &mapi32_export_anchor_41,
    &mapi32_export_anchor_42,
    &mapi32_export_anchor_43,
    &mapi32_export_anchor_44,
    &mapi32_export_anchor_45,
    &mapi32_export_anchor_46,
    &mapi32_export_anchor_47,
    &mapi32_export_anchor_48,
    &mapi32_export_anchor_49,
    &mapi32_export_anchor_50,
    &mapi32_export_anchor_51,
    &mapi32_export_anchor_52,
    &mapi32_export_anchor_53,
    &mapi32_export_anchor_54,
    &mapi32_export_anchor_55,
    &mapi32_export_anchor_56,
    &mapi32_export_anchor_57,
    &mapi32_export_anchor_58,
    &mapi32_export_anchor_59,
    &mapi32_export_anchor_60,
    &mapi32_export_anchor_61,
    &mapi32_export_anchor_62,
    &mapi32_export_anchor_63,
    &mapi32_export_anchor_64,
    &mapi32_export_anchor_65,
    &mapi32_export_anchor_66,
    &mapi32_export_anchor_67,
    &mapi32_export_anchor_68,
    &mapi32_export_anchor_69,
    &mapi32_export_anchor_70,
    &mapi32_export_anchor_71,
    &mapi32_export_anchor_72,
    &mapi32_export_anchor_73,
    &mapi32_export_anchor_74,
    &mapi32_export_anchor_75,
    &mapi32_export_anchor_76,
    &mapi32_export_anchor_77,
    &mapi32_export_anchor_78,
    &mapi32_export_anchor_79,
    &mapi32_export_anchor_80,
    &mapi32_export_anchor_81,
    &mapi32_export_anchor_82,
    &mapi32_export_anchor_83,
    &mapi32_export_anchor_84,
    &mapi32_export_anchor_85,
    &mapi32_export_anchor_86,
    0,
};
#elif defined(__aarch64__)
extern char mapi32_export_anchor_0 __asm__("CbOfEncoded");
extern char mapi32_export_anchor_1 __asm__("CreateIProp");
extern char mapi32_export_anchor_2 __asm__("DeinitMapiUtil");
extern char mapi32_export_anchor_3 __asm__("DllCanUnloadNow");
extern char mapi32_export_anchor_4 __asm__("DllGetClassObject");
extern char mapi32_export_anchor_5 __asm__("FBadColumnSet");
extern char mapi32_export_anchor_6 __asm__("FBadEntryList");
extern char mapi32_export_anchor_7 __asm__("FBadProp");
extern char mapi32_export_anchor_8 __asm__("FBadPropTag");
extern char mapi32_export_anchor_9 __asm__("FBadRglpszA");
extern char mapi32_export_anchor_10 __asm__("FBadRglpszW");
extern char mapi32_export_anchor_11 __asm__("FBadRow");
extern char mapi32_export_anchor_12 __asm__("FBadRowSet");
extern char mapi32_export_anchor_13 __asm__("FBinFromHex");
extern char mapi32_export_anchor_14 __asm__("FEqualNames");
extern char mapi32_export_anchor_15 __asm__("FGetComponentPath");
extern char mapi32_export_anchor_16 __asm__("FPropCompareProp");
extern char mapi32_export_anchor_17 __asm__("FPropContainsProp");
extern char mapi32_export_anchor_18 __asm__("FPropExists");
extern char mapi32_export_anchor_19 __asm__("FixMAPI");
extern char mapi32_export_anchor_20 __asm__("FreePadrlist");
extern char mapi32_export_anchor_21 __asm__("FreeProws");
extern char mapi32_export_anchor_22 __asm__("GetOutlookVersion");
extern char mapi32_export_anchor_23 __asm__("GetTnefStreamCodepage");
extern char mapi32_export_anchor_24 __asm__("HexFromBin");
extern char mapi32_export_anchor_25 __asm__("HrDispatchNotifications");
extern char mapi32_export_anchor_26 __asm__("HrGetOmiProvidersFlags");
extern char mapi32_export_anchor_27 __asm__("HrGetOneProp");
extern char mapi32_export_anchor_28 __asm__("HrQueryAllRows");
extern char mapi32_export_anchor_29 __asm__("HrSetOmiProvidersFlagsInvalid");
extern char mapi32_export_anchor_30 __asm__("HrSetOneProp");
extern char mapi32_export_anchor_31 __asm__("HrThisThreadAdviseSink");
extern char mapi32_export_anchor_32 __asm__("IsBadBoundedStringPtr");
extern char mapi32_export_anchor_33 __asm__("LPropCompareProp");
extern char mapi32_export_anchor_34 __asm__("LpValFindProp");
extern char mapi32_export_anchor_35 __asm__("MAPI32_FtAddFt");
extern char mapi32_export_anchor_36 __asm__("MAPI32_FtMulDw");
extern char mapi32_export_anchor_37 __asm__("MAPI32_FtMulDwDw");
extern char mapi32_export_anchor_38 __asm__("MAPI32_FtNegFt");
extern char mapi32_export_anchor_39 __asm__("MAPI32_FtSubFt");
extern char mapi32_export_anchor_40 __asm__("MAPIAddress");
extern char mapi32_export_anchor_41 __asm__("MAPIAdminProfiles");
extern char mapi32_export_anchor_42 __asm__("MAPIAllocateBuffer");
extern char mapi32_export_anchor_43 __asm__("MAPIAllocateMore");
extern char mapi32_export_anchor_44 __asm__("MAPIDeleteMail");
extern char mapi32_export_anchor_45 __asm__("MAPIDetails");
extern char mapi32_export_anchor_46 __asm__("MAPIFindNext");
extern char mapi32_export_anchor_47 __asm__("MAPIFreeBuffer");
extern char mapi32_export_anchor_48 __asm__("MAPIGetDefaultMalloc");
extern char mapi32_export_anchor_49 __asm__("MAPIInitialize");
extern char mapi32_export_anchor_50 __asm__("MAPILogoff");
extern char mapi32_export_anchor_51 __asm__("MAPILogon");
extern char mapi32_export_anchor_52 __asm__("MAPILogonEx");
extern char mapi32_export_anchor_53 __asm__("MAPIOpenFormMgr");
extern char mapi32_export_anchor_54 __asm__("MAPIOpenLocalFormContainer");
extern char mapi32_export_anchor_55 __asm__("MAPIReadMail");
extern char mapi32_export_anchor_56 __asm__("MAPIResolveName");
extern char mapi32_export_anchor_57 __asm__("MAPISaveMail");
extern char mapi32_export_anchor_58 __asm__("MAPISendDocuments");
extern char mapi32_export_anchor_59 __asm__("MAPISendMail");
extern char mapi32_export_anchor_60 __asm__("MAPISendMailW");
extern char mapi32_export_anchor_61 __asm__("MAPIUninitialize");
extern char mapi32_export_anchor_62 __asm__("MNLS_CompareStringW");
extern char mapi32_export_anchor_63 __asm__("MNLS_lstrcmpW");
extern char mapi32_export_anchor_64 __asm__("MNLS_lstrcpyW");
extern char mapi32_export_anchor_65 __asm__("MNLS_lstrlenW");
extern char mapi32_export_anchor_66 __asm__("OpenStreamOnFile");
extern char mapi32_export_anchor_67 __asm__("OpenTnefStream");
extern char mapi32_export_anchor_68 __asm__("OpenTnefStreamEx");
extern char mapi32_export_anchor_69 __asm__("PpropFindProp");
extern char mapi32_export_anchor_70 __asm__("PropCopyMore");
extern char mapi32_export_anchor_71 __asm__("RTFSync");
extern char mapi32_export_anchor_72 __asm__("ScCopyProps");
extern char mapi32_export_anchor_73 __asm__("ScCountProps");
extern char mapi32_export_anchor_74 __asm__("ScDupPropset");
extern char mapi32_export_anchor_75 __asm__("ScInitMapiUtil");
extern char mapi32_export_anchor_76 __asm__("ScRelocProps");
extern char mapi32_export_anchor_77 __asm__("SwapPlong");
extern char mapi32_export_anchor_78 __asm__("SwapPword");
extern char mapi32_export_anchor_79 __asm__("UFromSz");
extern char mapi32_export_anchor_80 __asm__("UlAddRef");
extern char mapi32_export_anchor_81 __asm__("UlFromSzHex");
extern char mapi32_export_anchor_82 __asm__("UlPropSize");
extern char mapi32_export_anchor_83 __asm__("UlRelease");
extern char mapi32_export_anchor_84 __asm__("WrapCompressedRTFStream");
extern char mapi32_export_anchor_85 __asm__("WrapProgress");
extern char mapi32_export_anchor_86 __asm__("cmc_query_configuration");
__attribute__((used)) static const void *const mapi32_export_anchors[] = {
    &mapi32_export_anchor_0,
    &mapi32_export_anchor_1,
    &mapi32_export_anchor_2,
    &mapi32_export_anchor_3,
    &mapi32_export_anchor_4,
    &mapi32_export_anchor_5,
    &mapi32_export_anchor_6,
    &mapi32_export_anchor_7,
    &mapi32_export_anchor_8,
    &mapi32_export_anchor_9,
    &mapi32_export_anchor_10,
    &mapi32_export_anchor_11,
    &mapi32_export_anchor_12,
    &mapi32_export_anchor_13,
    &mapi32_export_anchor_14,
    &mapi32_export_anchor_15,
    &mapi32_export_anchor_16,
    &mapi32_export_anchor_17,
    &mapi32_export_anchor_18,
    &mapi32_export_anchor_19,
    &mapi32_export_anchor_20,
    &mapi32_export_anchor_21,
    &mapi32_export_anchor_22,
    &mapi32_export_anchor_23,
    &mapi32_export_anchor_24,
    &mapi32_export_anchor_25,
    &mapi32_export_anchor_26,
    &mapi32_export_anchor_27,
    &mapi32_export_anchor_28,
    &mapi32_export_anchor_29,
    &mapi32_export_anchor_30,
    &mapi32_export_anchor_31,
    &mapi32_export_anchor_32,
    &mapi32_export_anchor_33,
    &mapi32_export_anchor_34,
    &mapi32_export_anchor_35,
    &mapi32_export_anchor_36,
    &mapi32_export_anchor_37,
    &mapi32_export_anchor_38,
    &mapi32_export_anchor_39,
    &mapi32_export_anchor_40,
    &mapi32_export_anchor_41,
    &mapi32_export_anchor_42,
    &mapi32_export_anchor_43,
    &mapi32_export_anchor_44,
    &mapi32_export_anchor_45,
    &mapi32_export_anchor_46,
    &mapi32_export_anchor_47,
    &mapi32_export_anchor_48,
    &mapi32_export_anchor_49,
    &mapi32_export_anchor_50,
    &mapi32_export_anchor_51,
    &mapi32_export_anchor_52,
    &mapi32_export_anchor_53,
    &mapi32_export_anchor_54,
    &mapi32_export_anchor_55,
    &mapi32_export_anchor_56,
    &mapi32_export_anchor_57,
    &mapi32_export_anchor_58,
    &mapi32_export_anchor_59,
    &mapi32_export_anchor_60,
    &mapi32_export_anchor_61,
    &mapi32_export_anchor_62,
    &mapi32_export_anchor_63,
    &mapi32_export_anchor_64,
    &mapi32_export_anchor_65,
    &mapi32_export_anchor_66,
    &mapi32_export_anchor_67,
    &mapi32_export_anchor_68,
    &mapi32_export_anchor_69,
    &mapi32_export_anchor_70,
    &mapi32_export_anchor_71,
    &mapi32_export_anchor_72,
    &mapi32_export_anchor_73,
    &mapi32_export_anchor_74,
    &mapi32_export_anchor_75,
    &mapi32_export_anchor_76,
    &mapi32_export_anchor_77,
    &mapi32_export_anchor_78,
    &mapi32_export_anchor_79,
    &mapi32_export_anchor_80,
    &mapi32_export_anchor_81,
    &mapi32_export_anchor_82,
    &mapi32_export_anchor_83,
    &mapi32_export_anchor_84,
    &mapi32_export_anchor_85,
    &mapi32_export_anchor_86,
    0,
};
#endif
