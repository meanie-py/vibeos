/* mpr is Rust (sdk/lib/rust/mpr-rust); a CMake target needs one TU. */
typedef int mpr_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char mpr_export_anchor_0 __asm__("_MultinetGetConnectionPerformanceA@8");
extern char mpr_export_anchor_1 __asm__("_MultinetGetConnectionPerformanceW@8");
extern char mpr_export_anchor_2 __asm__("_MultinetGetErrorTextA@12");
extern char mpr_export_anchor_3 __asm__("_MultinetGetErrorTextW@12");
extern char mpr_export_anchor_4 __asm__("_NPSAuthenticationDialogA@4");
extern char mpr_export_anchor_5 __asm__("_NPSCopyStringA@12");
extern char mpr_export_anchor_6 __asm__("_NPSDeviceGetNumberA@12");
extern char mpr_export_anchor_7 __asm__("_NPSDeviceGetStringA@16");
extern char mpr_export_anchor_8 __asm__("_NPSGetProviderHandleA@4");
extern char mpr_export_anchor_9 __asm__("_NPSGetProviderNameA@8");
extern char mpr_export_anchor_10 __asm__("_NPSGetSectionNameA@8");
extern char mpr_export_anchor_11 __asm__("_NPSNotifyGetContextA@4");
extern char mpr_export_anchor_12 __asm__("_NPSNotifyRegisterA@8");
extern char mpr_export_anchor_13 __asm__("_NPSSetCustomTextA@4");
extern char mpr_export_anchor_14 __asm__("_NPSSetExtendedErrorA@8");
extern char mpr_export_anchor_15 __asm__("_PwdChangePasswordA@16");
extern char mpr_export_anchor_16 __asm__("_PwdChangePasswordW@16");
extern char mpr_export_anchor_17 __asm__("_PwdGetPasswordStatusA@12");
extern char mpr_export_anchor_18 __asm__("_PwdGetPasswordStatusW@12");
extern char mpr_export_anchor_19 __asm__("_PwdSetPasswordStatusA@12");
extern char mpr_export_anchor_20 __asm__("_PwdSetPasswordStatusW@12");
extern char mpr_export_anchor_21 __asm__("_WNetAddConnection2A@16");
extern char mpr_export_anchor_22 __asm__("_WNetAddConnection2W@16");
extern char mpr_export_anchor_23 __asm__("_WNetAddConnection3A@20");
extern char mpr_export_anchor_24 __asm__("_WNetAddConnection3W@20");
extern char mpr_export_anchor_25 __asm__("_WNetAddConnectionA@12");
extern char mpr_export_anchor_26 __asm__("_WNetAddConnectionW@12");
extern char mpr_export_anchor_27 __asm__("_WNetCachePassword@24");
extern char mpr_export_anchor_28 __asm__("_WNetCancelConnection2A@12");
extern char mpr_export_anchor_29 __asm__("_WNetCancelConnection2W@12");
extern char mpr_export_anchor_30 __asm__("_WNetCancelConnectionA@8");
extern char mpr_export_anchor_31 __asm__("_WNetCancelConnectionW@8");
extern char mpr_export_anchor_32 __asm__("_WNetClearConnections@4");
extern char mpr_export_anchor_33 __asm__("_WNetCloseEnum@4");
extern char mpr_export_anchor_34 __asm__("_WNetConnectionDialog1A@4");
extern char mpr_export_anchor_35 __asm__("_WNetConnectionDialog1W@4");
extern char mpr_export_anchor_36 __asm__("_WNetConnectionDialog@8");
extern char mpr_export_anchor_37 __asm__("_WNetDisconnectDialog1A@4");
extern char mpr_export_anchor_38 __asm__("_WNetDisconnectDialog1W@4");
extern char mpr_export_anchor_39 __asm__("_WNetDisconnectDialog@8");
extern char mpr_export_anchor_40 __asm__("_WNetEnumCachedPasswords@20");
extern char mpr_export_anchor_41 __asm__("_WNetEnumResourceA@16");
extern char mpr_export_anchor_42 __asm__("_WNetEnumResourceW@16");
extern char mpr_export_anchor_43 __asm__("_WNetGetCachedPassword@20");
extern char mpr_export_anchor_44 __asm__("_WNetGetConnectionA@12");
extern char mpr_export_anchor_45 __asm__("_WNetGetConnectionW@12");
extern char mpr_export_anchor_46 __asm__("_WNetGetLastErrorA@20");
extern char mpr_export_anchor_47 __asm__("_WNetGetLastErrorW@20");
extern char mpr_export_anchor_48 __asm__("_WNetGetNetworkInformationA@8");
extern char mpr_export_anchor_49 __asm__("_WNetGetNetworkInformationW@8");
extern char mpr_export_anchor_50 __asm__("_WNetGetProviderNameA@12");
extern char mpr_export_anchor_51 __asm__("_WNetGetProviderNameW@12");
extern char mpr_export_anchor_52 __asm__("_WNetGetResourceInformationA@16");
extern char mpr_export_anchor_53 __asm__("_WNetGetResourceInformationW@16");
extern char mpr_export_anchor_54 __asm__("_WNetGetResourceParentA@12");
extern char mpr_export_anchor_55 __asm__("_WNetGetResourceParentW@12");
extern char mpr_export_anchor_56 __asm__("_WNetGetUniversalNameA@16");
extern char mpr_export_anchor_57 __asm__("_WNetGetUniversalNameW@16");
extern char mpr_export_anchor_58 __asm__("_WNetGetUserA@12");
extern char mpr_export_anchor_59 __asm__("_WNetGetUserW@12");
extern char mpr_export_anchor_60 __asm__("_WNetLogoffA@8");
extern char mpr_export_anchor_61 __asm__("_WNetLogoffW@8");
extern char mpr_export_anchor_62 __asm__("_WNetLogonA@8");
extern char mpr_export_anchor_63 __asm__("_WNetLogonW@8");
extern char mpr_export_anchor_64 __asm__("_WNetOpenEnumA@20");
extern char mpr_export_anchor_65 __asm__("_WNetOpenEnumW@20");
extern char mpr_export_anchor_66 __asm__("_WNetRemoveCachedPassword@12");
extern char mpr_export_anchor_67 __asm__("_WNetRestoreConnectionA@8");
extern char mpr_export_anchor_68 __asm__("_WNetRestoreConnectionW@8");
extern char mpr_export_anchor_69 __asm__("_WNetSetConnectionA@12");
extern char mpr_export_anchor_70 __asm__("_WNetSetConnectionW@12");
extern char mpr_export_anchor_71 __asm__("_WNetUseConnectionA@32");
extern char mpr_export_anchor_72 __asm__("_WNetUseConnectionW@32");
extern char mpr_export_anchor_73 __asm__("_WNetVerifyPasswordA@8");
extern char mpr_export_anchor_74 __asm__("_WNetVerifyPasswordW@8");
__attribute__((used)) static const void *const mpr_export_anchors[] = {
    &mpr_export_anchor_0,
    &mpr_export_anchor_1,
    &mpr_export_anchor_2,
    &mpr_export_anchor_3,
    &mpr_export_anchor_4,
    &mpr_export_anchor_5,
    &mpr_export_anchor_6,
    &mpr_export_anchor_7,
    &mpr_export_anchor_8,
    &mpr_export_anchor_9,
    &mpr_export_anchor_10,
    &mpr_export_anchor_11,
    &mpr_export_anchor_12,
    &mpr_export_anchor_13,
    &mpr_export_anchor_14,
    &mpr_export_anchor_15,
    &mpr_export_anchor_16,
    &mpr_export_anchor_17,
    &mpr_export_anchor_18,
    &mpr_export_anchor_19,
    &mpr_export_anchor_20,
    &mpr_export_anchor_21,
    &mpr_export_anchor_22,
    &mpr_export_anchor_23,
    &mpr_export_anchor_24,
    &mpr_export_anchor_25,
    &mpr_export_anchor_26,
    &mpr_export_anchor_27,
    &mpr_export_anchor_28,
    &mpr_export_anchor_29,
    &mpr_export_anchor_30,
    &mpr_export_anchor_31,
    &mpr_export_anchor_32,
    &mpr_export_anchor_33,
    &mpr_export_anchor_34,
    &mpr_export_anchor_35,
    &mpr_export_anchor_36,
    &mpr_export_anchor_37,
    &mpr_export_anchor_38,
    &mpr_export_anchor_39,
    &mpr_export_anchor_40,
    &mpr_export_anchor_41,
    &mpr_export_anchor_42,
    &mpr_export_anchor_43,
    &mpr_export_anchor_44,
    &mpr_export_anchor_45,
    &mpr_export_anchor_46,
    &mpr_export_anchor_47,
    &mpr_export_anchor_48,
    &mpr_export_anchor_49,
    &mpr_export_anchor_50,
    &mpr_export_anchor_51,
    &mpr_export_anchor_52,
    &mpr_export_anchor_53,
    &mpr_export_anchor_54,
    &mpr_export_anchor_55,
    &mpr_export_anchor_56,
    &mpr_export_anchor_57,
    &mpr_export_anchor_58,
    &mpr_export_anchor_59,
    &mpr_export_anchor_60,
    &mpr_export_anchor_61,
    &mpr_export_anchor_62,
    &mpr_export_anchor_63,
    &mpr_export_anchor_64,
    &mpr_export_anchor_65,
    &mpr_export_anchor_66,
    &mpr_export_anchor_67,
    &mpr_export_anchor_68,
    &mpr_export_anchor_69,
    &mpr_export_anchor_70,
    &mpr_export_anchor_71,
    &mpr_export_anchor_72,
    &mpr_export_anchor_73,
    &mpr_export_anchor_74,
    0,
};
#elif defined(__x86_64__)
extern char mpr_export_anchor_0 __asm__("MultinetGetConnectionPerformanceA");
extern char mpr_export_anchor_1 __asm__("MultinetGetConnectionPerformanceW");
extern char mpr_export_anchor_2 __asm__("MultinetGetErrorTextA");
extern char mpr_export_anchor_3 __asm__("MultinetGetErrorTextW");
extern char mpr_export_anchor_4 __asm__("NPSAuthenticationDialogA");
extern char mpr_export_anchor_5 __asm__("NPSCopyStringA");
extern char mpr_export_anchor_6 __asm__("NPSDeviceGetNumberA");
extern char mpr_export_anchor_7 __asm__("NPSDeviceGetStringA");
extern char mpr_export_anchor_8 __asm__("NPSGetProviderHandleA");
extern char mpr_export_anchor_9 __asm__("NPSGetProviderNameA");
extern char mpr_export_anchor_10 __asm__("NPSGetSectionNameA");
extern char mpr_export_anchor_11 __asm__("NPSNotifyGetContextA");
extern char mpr_export_anchor_12 __asm__("NPSNotifyRegisterA");
extern char mpr_export_anchor_13 __asm__("NPSSetCustomTextA");
extern char mpr_export_anchor_14 __asm__("NPSSetExtendedErrorA");
extern char mpr_export_anchor_15 __asm__("PwdChangePasswordA");
extern char mpr_export_anchor_16 __asm__("PwdChangePasswordW");
extern char mpr_export_anchor_17 __asm__("PwdGetPasswordStatusA");
extern char mpr_export_anchor_18 __asm__("PwdGetPasswordStatusW");
extern char mpr_export_anchor_19 __asm__("PwdSetPasswordStatusA");
extern char mpr_export_anchor_20 __asm__("PwdSetPasswordStatusW");
extern char mpr_export_anchor_21 __asm__("WNetAddConnection2A");
extern char mpr_export_anchor_22 __asm__("WNetAddConnection2W");
extern char mpr_export_anchor_23 __asm__("WNetAddConnection3A");
extern char mpr_export_anchor_24 __asm__("WNetAddConnection3W");
extern char mpr_export_anchor_25 __asm__("WNetAddConnectionA");
extern char mpr_export_anchor_26 __asm__("WNetAddConnectionW");
extern char mpr_export_anchor_27 __asm__("WNetCachePassword");
extern char mpr_export_anchor_28 __asm__("WNetCancelConnection2A");
extern char mpr_export_anchor_29 __asm__("WNetCancelConnection2W");
extern char mpr_export_anchor_30 __asm__("WNetCancelConnectionA");
extern char mpr_export_anchor_31 __asm__("WNetCancelConnectionW");
extern char mpr_export_anchor_32 __asm__("WNetClearConnections");
extern char mpr_export_anchor_33 __asm__("WNetCloseEnum");
extern char mpr_export_anchor_34 __asm__("WNetConnectionDialog");
extern char mpr_export_anchor_35 __asm__("WNetConnectionDialog1A");
extern char mpr_export_anchor_36 __asm__("WNetConnectionDialog1W");
extern char mpr_export_anchor_37 __asm__("WNetDisconnectDialog");
extern char mpr_export_anchor_38 __asm__("WNetDisconnectDialog1A");
extern char mpr_export_anchor_39 __asm__("WNetDisconnectDialog1W");
extern char mpr_export_anchor_40 __asm__("WNetEnumCachedPasswords");
extern char mpr_export_anchor_41 __asm__("WNetEnumResourceA");
extern char mpr_export_anchor_42 __asm__("WNetEnumResourceW");
extern char mpr_export_anchor_43 __asm__("WNetGetCachedPassword");
extern char mpr_export_anchor_44 __asm__("WNetGetConnectionA");
extern char mpr_export_anchor_45 __asm__("WNetGetConnectionW");
extern char mpr_export_anchor_46 __asm__("WNetGetLastErrorA");
extern char mpr_export_anchor_47 __asm__("WNetGetLastErrorW");
extern char mpr_export_anchor_48 __asm__("WNetGetNetworkInformationA");
extern char mpr_export_anchor_49 __asm__("WNetGetNetworkInformationW");
extern char mpr_export_anchor_50 __asm__("WNetGetProviderNameA");
extern char mpr_export_anchor_51 __asm__("WNetGetProviderNameW");
extern char mpr_export_anchor_52 __asm__("WNetGetResourceInformationA");
extern char mpr_export_anchor_53 __asm__("WNetGetResourceInformationW");
extern char mpr_export_anchor_54 __asm__("WNetGetResourceParentA");
extern char mpr_export_anchor_55 __asm__("WNetGetResourceParentW");
extern char mpr_export_anchor_56 __asm__("WNetGetUniversalNameA");
extern char mpr_export_anchor_57 __asm__("WNetGetUniversalNameW");
extern char mpr_export_anchor_58 __asm__("WNetGetUserA");
extern char mpr_export_anchor_59 __asm__("WNetGetUserW");
extern char mpr_export_anchor_60 __asm__("WNetLogoffA");
extern char mpr_export_anchor_61 __asm__("WNetLogoffW");
extern char mpr_export_anchor_62 __asm__("WNetLogonA");
extern char mpr_export_anchor_63 __asm__("WNetLogonW");
extern char mpr_export_anchor_64 __asm__("WNetOpenEnumA");
extern char mpr_export_anchor_65 __asm__("WNetOpenEnumW");
extern char mpr_export_anchor_66 __asm__("WNetRemoveCachedPassword");
extern char mpr_export_anchor_67 __asm__("WNetRestoreConnectionA");
extern char mpr_export_anchor_68 __asm__("WNetRestoreConnectionW");
extern char mpr_export_anchor_69 __asm__("WNetSetConnectionA");
extern char mpr_export_anchor_70 __asm__("WNetSetConnectionW");
extern char mpr_export_anchor_71 __asm__("WNetUseConnectionA");
extern char mpr_export_anchor_72 __asm__("WNetUseConnectionW");
extern char mpr_export_anchor_73 __asm__("WNetVerifyPasswordA");
extern char mpr_export_anchor_74 __asm__("WNetVerifyPasswordW");
__attribute__((used)) static const void *const mpr_export_anchors[] = {
    &mpr_export_anchor_0,
    &mpr_export_anchor_1,
    &mpr_export_anchor_2,
    &mpr_export_anchor_3,
    &mpr_export_anchor_4,
    &mpr_export_anchor_5,
    &mpr_export_anchor_6,
    &mpr_export_anchor_7,
    &mpr_export_anchor_8,
    &mpr_export_anchor_9,
    &mpr_export_anchor_10,
    &mpr_export_anchor_11,
    &mpr_export_anchor_12,
    &mpr_export_anchor_13,
    &mpr_export_anchor_14,
    &mpr_export_anchor_15,
    &mpr_export_anchor_16,
    &mpr_export_anchor_17,
    &mpr_export_anchor_18,
    &mpr_export_anchor_19,
    &mpr_export_anchor_20,
    &mpr_export_anchor_21,
    &mpr_export_anchor_22,
    &mpr_export_anchor_23,
    &mpr_export_anchor_24,
    &mpr_export_anchor_25,
    &mpr_export_anchor_26,
    &mpr_export_anchor_27,
    &mpr_export_anchor_28,
    &mpr_export_anchor_29,
    &mpr_export_anchor_30,
    &mpr_export_anchor_31,
    &mpr_export_anchor_32,
    &mpr_export_anchor_33,
    &mpr_export_anchor_34,
    &mpr_export_anchor_35,
    &mpr_export_anchor_36,
    &mpr_export_anchor_37,
    &mpr_export_anchor_38,
    &mpr_export_anchor_39,
    &mpr_export_anchor_40,
    &mpr_export_anchor_41,
    &mpr_export_anchor_42,
    &mpr_export_anchor_43,
    &mpr_export_anchor_44,
    &mpr_export_anchor_45,
    &mpr_export_anchor_46,
    &mpr_export_anchor_47,
    &mpr_export_anchor_48,
    &mpr_export_anchor_49,
    &mpr_export_anchor_50,
    &mpr_export_anchor_51,
    &mpr_export_anchor_52,
    &mpr_export_anchor_53,
    &mpr_export_anchor_54,
    &mpr_export_anchor_55,
    &mpr_export_anchor_56,
    &mpr_export_anchor_57,
    &mpr_export_anchor_58,
    &mpr_export_anchor_59,
    &mpr_export_anchor_60,
    &mpr_export_anchor_61,
    &mpr_export_anchor_62,
    &mpr_export_anchor_63,
    &mpr_export_anchor_64,
    &mpr_export_anchor_65,
    &mpr_export_anchor_66,
    &mpr_export_anchor_67,
    &mpr_export_anchor_68,
    &mpr_export_anchor_69,
    &mpr_export_anchor_70,
    &mpr_export_anchor_71,
    &mpr_export_anchor_72,
    &mpr_export_anchor_73,
    &mpr_export_anchor_74,
    0,
};
#elif defined(__aarch64__)
extern char mpr_export_anchor_0 __asm__("MultinetGetConnectionPerformanceA");
extern char mpr_export_anchor_1 __asm__("MultinetGetConnectionPerformanceW");
extern char mpr_export_anchor_2 __asm__("MultinetGetErrorTextA");
extern char mpr_export_anchor_3 __asm__("MultinetGetErrorTextW");
extern char mpr_export_anchor_4 __asm__("NPSAuthenticationDialogA");
extern char mpr_export_anchor_5 __asm__("NPSCopyStringA");
extern char mpr_export_anchor_6 __asm__("NPSDeviceGetNumberA");
extern char mpr_export_anchor_7 __asm__("NPSDeviceGetStringA");
extern char mpr_export_anchor_8 __asm__("NPSGetProviderHandleA");
extern char mpr_export_anchor_9 __asm__("NPSGetProviderNameA");
extern char mpr_export_anchor_10 __asm__("NPSGetSectionNameA");
extern char mpr_export_anchor_11 __asm__("NPSNotifyGetContextA");
extern char mpr_export_anchor_12 __asm__("NPSNotifyRegisterA");
extern char mpr_export_anchor_13 __asm__("NPSSetCustomTextA");
extern char mpr_export_anchor_14 __asm__("NPSSetExtendedErrorA");
extern char mpr_export_anchor_15 __asm__("PwdChangePasswordA");
extern char mpr_export_anchor_16 __asm__("PwdChangePasswordW");
extern char mpr_export_anchor_17 __asm__("PwdGetPasswordStatusA");
extern char mpr_export_anchor_18 __asm__("PwdGetPasswordStatusW");
extern char mpr_export_anchor_19 __asm__("PwdSetPasswordStatusA");
extern char mpr_export_anchor_20 __asm__("PwdSetPasswordStatusW");
extern char mpr_export_anchor_21 __asm__("WNetAddConnection2A");
extern char mpr_export_anchor_22 __asm__("WNetAddConnection2W");
extern char mpr_export_anchor_23 __asm__("WNetAddConnection3A");
extern char mpr_export_anchor_24 __asm__("WNetAddConnection3W");
extern char mpr_export_anchor_25 __asm__("WNetAddConnectionA");
extern char mpr_export_anchor_26 __asm__("WNetAddConnectionW");
extern char mpr_export_anchor_27 __asm__("WNetCachePassword");
extern char mpr_export_anchor_28 __asm__("WNetCancelConnection2A");
extern char mpr_export_anchor_29 __asm__("WNetCancelConnection2W");
extern char mpr_export_anchor_30 __asm__("WNetCancelConnectionA");
extern char mpr_export_anchor_31 __asm__("WNetCancelConnectionW");
extern char mpr_export_anchor_32 __asm__("WNetClearConnections");
extern char mpr_export_anchor_33 __asm__("WNetCloseEnum");
extern char mpr_export_anchor_34 __asm__("WNetConnectionDialog");
extern char mpr_export_anchor_35 __asm__("WNetConnectionDialog1A");
extern char mpr_export_anchor_36 __asm__("WNetConnectionDialog1W");
extern char mpr_export_anchor_37 __asm__("WNetDisconnectDialog");
extern char mpr_export_anchor_38 __asm__("WNetDisconnectDialog1A");
extern char mpr_export_anchor_39 __asm__("WNetDisconnectDialog1W");
extern char mpr_export_anchor_40 __asm__("WNetEnumCachedPasswords");
extern char mpr_export_anchor_41 __asm__("WNetEnumResourceA");
extern char mpr_export_anchor_42 __asm__("WNetEnumResourceW");
extern char mpr_export_anchor_43 __asm__("WNetGetCachedPassword");
extern char mpr_export_anchor_44 __asm__("WNetGetConnectionA");
extern char mpr_export_anchor_45 __asm__("WNetGetConnectionW");
extern char mpr_export_anchor_46 __asm__("WNetGetLastErrorA");
extern char mpr_export_anchor_47 __asm__("WNetGetLastErrorW");
extern char mpr_export_anchor_48 __asm__("WNetGetNetworkInformationA");
extern char mpr_export_anchor_49 __asm__("WNetGetNetworkInformationW");
extern char mpr_export_anchor_50 __asm__("WNetGetProviderNameA");
extern char mpr_export_anchor_51 __asm__("WNetGetProviderNameW");
extern char mpr_export_anchor_52 __asm__("WNetGetResourceInformationA");
extern char mpr_export_anchor_53 __asm__("WNetGetResourceInformationW");
extern char mpr_export_anchor_54 __asm__("WNetGetResourceParentA");
extern char mpr_export_anchor_55 __asm__("WNetGetResourceParentW");
extern char mpr_export_anchor_56 __asm__("WNetGetUniversalNameA");
extern char mpr_export_anchor_57 __asm__("WNetGetUniversalNameW");
extern char mpr_export_anchor_58 __asm__("WNetGetUserA");
extern char mpr_export_anchor_59 __asm__("WNetGetUserW");
extern char mpr_export_anchor_60 __asm__("WNetLogoffA");
extern char mpr_export_anchor_61 __asm__("WNetLogoffW");
extern char mpr_export_anchor_62 __asm__("WNetLogonA");
extern char mpr_export_anchor_63 __asm__("WNetLogonW");
extern char mpr_export_anchor_64 __asm__("WNetOpenEnumA");
extern char mpr_export_anchor_65 __asm__("WNetOpenEnumW");
extern char mpr_export_anchor_66 __asm__("WNetRemoveCachedPassword");
extern char mpr_export_anchor_67 __asm__("WNetRestoreConnectionA");
extern char mpr_export_anchor_68 __asm__("WNetRestoreConnectionW");
extern char mpr_export_anchor_69 __asm__("WNetSetConnectionA");
extern char mpr_export_anchor_70 __asm__("WNetSetConnectionW");
extern char mpr_export_anchor_71 __asm__("WNetUseConnectionA");
extern char mpr_export_anchor_72 __asm__("WNetUseConnectionW");
extern char mpr_export_anchor_73 __asm__("WNetVerifyPasswordA");
extern char mpr_export_anchor_74 __asm__("WNetVerifyPasswordW");
__attribute__((used)) static const void *const mpr_export_anchors[] = {
    &mpr_export_anchor_0,
    &mpr_export_anchor_1,
    &mpr_export_anchor_2,
    &mpr_export_anchor_3,
    &mpr_export_anchor_4,
    &mpr_export_anchor_5,
    &mpr_export_anchor_6,
    &mpr_export_anchor_7,
    &mpr_export_anchor_8,
    &mpr_export_anchor_9,
    &mpr_export_anchor_10,
    &mpr_export_anchor_11,
    &mpr_export_anchor_12,
    &mpr_export_anchor_13,
    &mpr_export_anchor_14,
    &mpr_export_anchor_15,
    &mpr_export_anchor_16,
    &mpr_export_anchor_17,
    &mpr_export_anchor_18,
    &mpr_export_anchor_19,
    &mpr_export_anchor_20,
    &mpr_export_anchor_21,
    &mpr_export_anchor_22,
    &mpr_export_anchor_23,
    &mpr_export_anchor_24,
    &mpr_export_anchor_25,
    &mpr_export_anchor_26,
    &mpr_export_anchor_27,
    &mpr_export_anchor_28,
    &mpr_export_anchor_29,
    &mpr_export_anchor_30,
    &mpr_export_anchor_31,
    &mpr_export_anchor_32,
    &mpr_export_anchor_33,
    &mpr_export_anchor_34,
    &mpr_export_anchor_35,
    &mpr_export_anchor_36,
    &mpr_export_anchor_37,
    &mpr_export_anchor_38,
    &mpr_export_anchor_39,
    &mpr_export_anchor_40,
    &mpr_export_anchor_41,
    &mpr_export_anchor_42,
    &mpr_export_anchor_43,
    &mpr_export_anchor_44,
    &mpr_export_anchor_45,
    &mpr_export_anchor_46,
    &mpr_export_anchor_47,
    &mpr_export_anchor_48,
    &mpr_export_anchor_49,
    &mpr_export_anchor_50,
    &mpr_export_anchor_51,
    &mpr_export_anchor_52,
    &mpr_export_anchor_53,
    &mpr_export_anchor_54,
    &mpr_export_anchor_55,
    &mpr_export_anchor_56,
    &mpr_export_anchor_57,
    &mpr_export_anchor_58,
    &mpr_export_anchor_59,
    &mpr_export_anchor_60,
    &mpr_export_anchor_61,
    &mpr_export_anchor_62,
    &mpr_export_anchor_63,
    &mpr_export_anchor_64,
    &mpr_export_anchor_65,
    &mpr_export_anchor_66,
    &mpr_export_anchor_67,
    &mpr_export_anchor_68,
    &mpr_export_anchor_69,
    &mpr_export_anchor_70,
    &mpr_export_anchor_71,
    &mpr_export_anchor_72,
    &mpr_export_anchor_73,
    &mpr_export_anchor_74,
    0,
};
#endif
