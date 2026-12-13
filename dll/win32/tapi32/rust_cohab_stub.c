/* tapi32 is Rust (sdk/lib/rust/tapi32-rust); a CMake target needs one TU. */
typedef int tapi32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char tapi32_export_anchor_0 __asm__("_lineAccept@12");
extern char tapi32_export_anchor_1 __asm__("_lineAddProviderA@12");
extern char tapi32_export_anchor_2 __asm__("_lineAddProviderW@12");
extern char tapi32_export_anchor_3 __asm__("_lineAddToConference@8");
extern char tapi32_export_anchor_4 __asm__("_lineAnswer@12");
extern char tapi32_export_anchor_5 __asm__("_lineBlindTransferA@12");
extern char tapi32_export_anchor_6 __asm__("_lineClose@4");
extern char tapi32_export_anchor_7 __asm__("_lineCompleteCall@16");
extern char tapi32_export_anchor_8 __asm__("_lineCompleteTransfer@16");
extern char tapi32_export_anchor_9 __asm__("_lineConfigDialogA@12");
extern char tapi32_export_anchor_10 __asm__("_lineConfigDialogEditA@24");
extern char tapi32_export_anchor_11 __asm__("_lineConfigDialogW@12");
extern char tapi32_export_anchor_12 __asm__("_lineConfigProvider@8");
extern char tapi32_export_anchor_13 __asm__("_lineDeallocateCall@4");
extern char tapi32_export_anchor_14 __asm__("_lineDevSpecific@20");
extern char tapi32_export_anchor_15 __asm__("_lineDevSpecificFeature@16");
extern char tapi32_export_anchor_16 __asm__("_lineDialA@12");
extern char tapi32_export_anchor_17 __asm__("_lineDialW@12");
extern char tapi32_export_anchor_18 __asm__("_lineDrop@12");
extern char tapi32_export_anchor_19 __asm__("_lineForwardA@28");
extern char tapi32_export_anchor_20 __asm__("_lineGatherDigitsA@28");
extern char tapi32_export_anchor_21 __asm__("_lineGenerateDigitsA@16");
extern char tapi32_export_anchor_22 __asm__("_lineGenerateTone@20");
extern char tapi32_export_anchor_23 __asm__("_lineGetAddressCapsA@24");
extern char tapi32_export_anchor_24 __asm__("_lineGetAddressIDA@20");
extern char tapi32_export_anchor_25 __asm__("_lineGetAddressStatusA@12");
extern char tapi32_export_anchor_26 __asm__("_lineGetAppPriorityA@24");
extern char tapi32_export_anchor_27 __asm__("_lineGetCallInfoA@8");
extern char tapi32_export_anchor_28 __asm__("_lineGetCallInfoW@8");
extern char tapi32_export_anchor_29 __asm__("_lineGetCallStatus@8");
extern char tapi32_export_anchor_30 __asm__("_lineGetConfRelatedCalls@8");
extern char tapi32_export_anchor_31 __asm__("_lineGetCountryA@12");
extern char tapi32_export_anchor_32 __asm__("_lineGetCountryW@12");
extern char tapi32_export_anchor_33 __asm__("_lineGetDevCapsA@20");
extern char tapi32_export_anchor_34 __asm__("_lineGetDevCapsW@20");
extern char tapi32_export_anchor_35 __asm__("_lineGetDevConfigA@12");
extern char tapi32_export_anchor_36 __asm__("_lineGetDevConfigW@12");
extern char tapi32_export_anchor_37 __asm__("_lineGetIDA@24");
extern char tapi32_export_anchor_38 __asm__("_lineGetIDW@24");
extern char tapi32_export_anchor_39 __asm__("_lineGetIconA@12");
extern char tapi32_export_anchor_40 __asm__("_lineGetIconW@12");
extern char tapi32_export_anchor_41 __asm__("_lineGetLineDevStatusA@8");
extern char tapi32_export_anchor_42 __asm__("_lineGetMessage@12");
extern char tapi32_export_anchor_43 __asm__("_lineGetNewCalls@16");
extern char tapi32_export_anchor_44 __asm__("_lineGetNumRings@12");
extern char tapi32_export_anchor_45 __asm__("_lineGetProviderListA@8");
extern char tapi32_export_anchor_46 __asm__("_lineGetProviderListW@8");
extern char tapi32_export_anchor_47 __asm__("_lineGetRequestA@12");
extern char tapi32_export_anchor_48 __asm__("_lineGetStatusMessages@12");
extern char tapi32_export_anchor_49 __asm__("_lineGetTranslateCapsA@12");
extern char tapi32_export_anchor_50 __asm__("_lineGetTranslateCapsW@12");
extern char tapi32_export_anchor_51 __asm__("_lineHandoffA@12");
extern char tapi32_export_anchor_52 __asm__("_lineHold@4");
extern char tapi32_export_anchor_53 __asm__("_lineInitialize@20");
extern char tapi32_export_anchor_54 __asm__("_lineInitializeExA@28");
extern char tapi32_export_anchor_55 __asm__("_lineInitializeExW@28");
extern char tapi32_export_anchor_56 __asm__("_lineMakeCallA@20");
extern char tapi32_export_anchor_57 __asm__("_lineMakeCallW@20");
extern char tapi32_export_anchor_58 __asm__("_lineMonitorDigits@8");
extern char tapi32_export_anchor_59 __asm__("_lineMonitorMedia@8");
extern char tapi32_export_anchor_60 __asm__("_lineMonitorTones@12");
extern char tapi32_export_anchor_61 __asm__("_lineNegotiateAPIVersion@24");
extern char tapi32_export_anchor_62 __asm__("_lineNegotiateExtVersion@24");
extern char tapi32_export_anchor_63 __asm__("_lineOpenA@36");
extern char tapi32_export_anchor_64 __asm__("_lineOpenW@36");
extern char tapi32_export_anchor_65 __asm__("_lineParkA@16");
extern char tapi32_export_anchor_66 __asm__("_linePickupA@20");
extern char tapi32_export_anchor_67 __asm__("_linePrepareAddToConferenceA@12");
extern char tapi32_export_anchor_68 __asm__("_lineRedirectA@12");
extern char tapi32_export_anchor_69 __asm__("_lineRegisterRequestRecipient@16");
extern char tapi32_export_anchor_70 __asm__("_lineReleaseUserUserInfo@4");
extern char tapi32_export_anchor_71 __asm__("_lineRemoveFromConference@4");
extern char tapi32_export_anchor_72 __asm__("_lineRemoveProvider@8");
extern char tapi32_export_anchor_73 __asm__("_lineSecureCall@4");
extern char tapi32_export_anchor_74 __asm__("_lineSendUserUserInfo@12");
extern char tapi32_export_anchor_75 __asm__("_lineSetAppPriorityA@24");
extern char tapi32_export_anchor_76 __asm__("_lineSetAppSpecific@8");
extern char tapi32_export_anchor_77 __asm__("_lineSetCallParams@20");
extern char tapi32_export_anchor_78 __asm__("_lineSetCallPrivilege@8");
extern char tapi32_export_anchor_79 __asm__("_lineSetCurrentLocation@8");
extern char tapi32_export_anchor_80 __asm__("_lineSetDevConfigA@16");
extern char tapi32_export_anchor_81 __asm__("_lineSetDevConfigW@16");
extern char tapi32_export_anchor_82 __asm__("_lineSetMediaControl@48");
extern char tapi32_export_anchor_83 __asm__("_lineSetMediaMode@8");
extern char tapi32_export_anchor_84 __asm__("_lineSetNumRings@12");
extern char tapi32_export_anchor_85 __asm__("_lineSetStatusMessages@12");
extern char tapi32_export_anchor_86 __asm__("_lineSetTerminal@28");
extern char tapi32_export_anchor_87 __asm__("_lineSetTollListA@16");
extern char tapi32_export_anchor_88 __asm__("_lineSetupConferenceA@24");
extern char tapi32_export_anchor_89 __asm__("_lineSetupTransferA@12");
extern char tapi32_export_anchor_90 __asm__("_lineShutdown@4");
extern char tapi32_export_anchor_91 __asm__("_lineSwapHold@8");
extern char tapi32_export_anchor_92 __asm__("_lineTranslateAddressA@28");
extern char tapi32_export_anchor_93 __asm__("_lineTranslateAddressW@28");
extern char tapi32_export_anchor_94 __asm__("_lineTranslateDialogA@20");
extern char tapi32_export_anchor_95 __asm__("_lineTranslateDialogW@20");
extern char tapi32_export_anchor_96 __asm__("_lineUncompleteCall@8");
extern char tapi32_export_anchor_97 __asm__("_lineUnhold@4");
extern char tapi32_export_anchor_98 __asm__("_lineUnparkA@16");
extern char tapi32_export_anchor_99 __asm__("_phoneClose@4");
extern char tapi32_export_anchor_100 __asm__("_phoneConfigDialogA@12");
extern char tapi32_export_anchor_101 __asm__("_phoneDevSpecific@12");
extern char tapi32_export_anchor_102 __asm__("_phoneGetButtonInfoA@12");
extern char tapi32_export_anchor_103 __asm__("_phoneGetData@16");
extern char tapi32_export_anchor_104 __asm__("_phoneGetDevCapsA@20");
extern char tapi32_export_anchor_105 __asm__("_phoneGetDisplay@8");
extern char tapi32_export_anchor_106 __asm__("_phoneGetGain@12");
extern char tapi32_export_anchor_107 __asm__("_phoneGetHookSwitch@8");
extern char tapi32_export_anchor_108 __asm__("_phoneGetIDA@12");
extern char tapi32_export_anchor_109 __asm__("_phoneGetIconA@12");
extern char tapi32_export_anchor_110 __asm__("_phoneGetLamp@12");
extern char tapi32_export_anchor_111 __asm__("_phoneGetMessage@12");
extern char tapi32_export_anchor_112 __asm__("_phoneGetRing@12");
extern char tapi32_export_anchor_113 __asm__("_phoneGetStatusA@8");
extern char tapi32_export_anchor_114 __asm__("_phoneGetStatusMessages@16");
extern char tapi32_export_anchor_115 __asm__("_phoneGetVolume@12");
extern char tapi32_export_anchor_116 __asm__("_phoneInitialize@20");
extern char tapi32_export_anchor_117 __asm__("_phoneInitializeExA@28");
extern char tapi32_export_anchor_118 __asm__("_phoneInitializeExW@28");
extern char tapi32_export_anchor_119 __asm__("_phoneNegotiateAPIVersion@24");
extern char tapi32_export_anchor_120 __asm__("_phoneNegotiateExtVersion@24");
extern char tapi32_export_anchor_121 __asm__("_phoneOpen@28");
extern char tapi32_export_anchor_122 __asm__("_phoneSetButtonInfoA@12");
extern char tapi32_export_anchor_123 __asm__("_phoneSetData@16");
extern char tapi32_export_anchor_124 __asm__("_phoneSetDisplay@20");
extern char tapi32_export_anchor_125 __asm__("_phoneSetGain@12");
extern char tapi32_export_anchor_126 __asm__("_phoneSetHookSwitch@12");
extern char tapi32_export_anchor_127 __asm__("_phoneSetLamp@12");
extern char tapi32_export_anchor_128 __asm__("_phoneSetRing@12");
extern char tapi32_export_anchor_129 __asm__("_phoneSetStatusMessages@16");
extern char tapi32_export_anchor_130 __asm__("_phoneSetVolume@12");
extern char tapi32_export_anchor_131 __asm__("_phoneShutdown@4");
extern char tapi32_export_anchor_132 __asm__("_tapiGetLocationInfoA@8");
extern char tapi32_export_anchor_133 __asm__("_tapiGetLocationInfoW@8");
extern char tapi32_export_anchor_134 __asm__("_tapiRequestMakeCallA@16");
__attribute__((used)) static const void *const tapi32_export_anchors[] = {
    &tapi32_export_anchor_0,
    &tapi32_export_anchor_1,
    &tapi32_export_anchor_2,
    &tapi32_export_anchor_3,
    &tapi32_export_anchor_4,
    &tapi32_export_anchor_5,
    &tapi32_export_anchor_6,
    &tapi32_export_anchor_7,
    &tapi32_export_anchor_8,
    &tapi32_export_anchor_9,
    &tapi32_export_anchor_10,
    &tapi32_export_anchor_11,
    &tapi32_export_anchor_12,
    &tapi32_export_anchor_13,
    &tapi32_export_anchor_14,
    &tapi32_export_anchor_15,
    &tapi32_export_anchor_16,
    &tapi32_export_anchor_17,
    &tapi32_export_anchor_18,
    &tapi32_export_anchor_19,
    &tapi32_export_anchor_20,
    &tapi32_export_anchor_21,
    &tapi32_export_anchor_22,
    &tapi32_export_anchor_23,
    &tapi32_export_anchor_24,
    &tapi32_export_anchor_25,
    &tapi32_export_anchor_26,
    &tapi32_export_anchor_27,
    &tapi32_export_anchor_28,
    &tapi32_export_anchor_29,
    &tapi32_export_anchor_30,
    &tapi32_export_anchor_31,
    &tapi32_export_anchor_32,
    &tapi32_export_anchor_33,
    &tapi32_export_anchor_34,
    &tapi32_export_anchor_35,
    &tapi32_export_anchor_36,
    &tapi32_export_anchor_37,
    &tapi32_export_anchor_38,
    &tapi32_export_anchor_39,
    &tapi32_export_anchor_40,
    &tapi32_export_anchor_41,
    &tapi32_export_anchor_42,
    &tapi32_export_anchor_43,
    &tapi32_export_anchor_44,
    &tapi32_export_anchor_45,
    &tapi32_export_anchor_46,
    &tapi32_export_anchor_47,
    &tapi32_export_anchor_48,
    &tapi32_export_anchor_49,
    &tapi32_export_anchor_50,
    &tapi32_export_anchor_51,
    &tapi32_export_anchor_52,
    &tapi32_export_anchor_53,
    &tapi32_export_anchor_54,
    &tapi32_export_anchor_55,
    &tapi32_export_anchor_56,
    &tapi32_export_anchor_57,
    &tapi32_export_anchor_58,
    &tapi32_export_anchor_59,
    &tapi32_export_anchor_60,
    &tapi32_export_anchor_61,
    &tapi32_export_anchor_62,
    &tapi32_export_anchor_63,
    &tapi32_export_anchor_64,
    &tapi32_export_anchor_65,
    &tapi32_export_anchor_66,
    &tapi32_export_anchor_67,
    &tapi32_export_anchor_68,
    &tapi32_export_anchor_69,
    &tapi32_export_anchor_70,
    &tapi32_export_anchor_71,
    &tapi32_export_anchor_72,
    &tapi32_export_anchor_73,
    &tapi32_export_anchor_74,
    &tapi32_export_anchor_75,
    &tapi32_export_anchor_76,
    &tapi32_export_anchor_77,
    &tapi32_export_anchor_78,
    &tapi32_export_anchor_79,
    &tapi32_export_anchor_80,
    &tapi32_export_anchor_81,
    &tapi32_export_anchor_82,
    &tapi32_export_anchor_83,
    &tapi32_export_anchor_84,
    &tapi32_export_anchor_85,
    &tapi32_export_anchor_86,
    &tapi32_export_anchor_87,
    &tapi32_export_anchor_88,
    &tapi32_export_anchor_89,
    &tapi32_export_anchor_90,
    &tapi32_export_anchor_91,
    &tapi32_export_anchor_92,
    &tapi32_export_anchor_93,
    &tapi32_export_anchor_94,
    &tapi32_export_anchor_95,
    &tapi32_export_anchor_96,
    &tapi32_export_anchor_97,
    &tapi32_export_anchor_98,
    &tapi32_export_anchor_99,
    &tapi32_export_anchor_100,
    &tapi32_export_anchor_101,
    &tapi32_export_anchor_102,
    &tapi32_export_anchor_103,
    &tapi32_export_anchor_104,
    &tapi32_export_anchor_105,
    &tapi32_export_anchor_106,
    &tapi32_export_anchor_107,
    &tapi32_export_anchor_108,
    &tapi32_export_anchor_109,
    &tapi32_export_anchor_110,
    &tapi32_export_anchor_111,
    &tapi32_export_anchor_112,
    &tapi32_export_anchor_113,
    &tapi32_export_anchor_114,
    &tapi32_export_anchor_115,
    &tapi32_export_anchor_116,
    &tapi32_export_anchor_117,
    &tapi32_export_anchor_118,
    &tapi32_export_anchor_119,
    &tapi32_export_anchor_120,
    &tapi32_export_anchor_121,
    &tapi32_export_anchor_122,
    &tapi32_export_anchor_123,
    &tapi32_export_anchor_124,
    &tapi32_export_anchor_125,
    &tapi32_export_anchor_126,
    &tapi32_export_anchor_127,
    &tapi32_export_anchor_128,
    &tapi32_export_anchor_129,
    &tapi32_export_anchor_130,
    &tapi32_export_anchor_131,
    &tapi32_export_anchor_132,
    &tapi32_export_anchor_133,
    &tapi32_export_anchor_134,
    0,
};
#elif defined(__x86_64__)
extern char tapi32_export_anchor_0 __asm__("lineAccept");
extern char tapi32_export_anchor_1 __asm__("lineAddProviderA");
extern char tapi32_export_anchor_2 __asm__("lineAddProviderW");
extern char tapi32_export_anchor_3 __asm__("lineAddToConference");
extern char tapi32_export_anchor_4 __asm__("lineAnswer");
extern char tapi32_export_anchor_5 __asm__("lineBlindTransferA");
extern char tapi32_export_anchor_6 __asm__("lineClose");
extern char tapi32_export_anchor_7 __asm__("lineCompleteCall");
extern char tapi32_export_anchor_8 __asm__("lineCompleteTransfer");
extern char tapi32_export_anchor_9 __asm__("lineConfigDialogA");
extern char tapi32_export_anchor_10 __asm__("lineConfigDialogEditA");
extern char tapi32_export_anchor_11 __asm__("lineConfigDialogW");
extern char tapi32_export_anchor_12 __asm__("lineConfigProvider");
extern char tapi32_export_anchor_13 __asm__("lineDeallocateCall");
extern char tapi32_export_anchor_14 __asm__("lineDevSpecific");
extern char tapi32_export_anchor_15 __asm__("lineDevSpecificFeature");
extern char tapi32_export_anchor_16 __asm__("lineDialA");
extern char tapi32_export_anchor_17 __asm__("lineDialW");
extern char tapi32_export_anchor_18 __asm__("lineDrop");
extern char tapi32_export_anchor_19 __asm__("lineForwardA");
extern char tapi32_export_anchor_20 __asm__("lineGatherDigitsA");
extern char tapi32_export_anchor_21 __asm__("lineGenerateDigitsA");
extern char tapi32_export_anchor_22 __asm__("lineGenerateTone");
extern char tapi32_export_anchor_23 __asm__("lineGetAddressCapsA");
extern char tapi32_export_anchor_24 __asm__("lineGetAddressIDA");
extern char tapi32_export_anchor_25 __asm__("lineGetAddressStatusA");
extern char tapi32_export_anchor_26 __asm__("lineGetAppPriorityA");
extern char tapi32_export_anchor_27 __asm__("lineGetCallInfoA");
extern char tapi32_export_anchor_28 __asm__("lineGetCallInfoW");
extern char tapi32_export_anchor_29 __asm__("lineGetCallStatus");
extern char tapi32_export_anchor_30 __asm__("lineGetConfRelatedCalls");
extern char tapi32_export_anchor_31 __asm__("lineGetCountryA");
extern char tapi32_export_anchor_32 __asm__("lineGetCountryW");
extern char tapi32_export_anchor_33 __asm__("lineGetDevCapsA");
extern char tapi32_export_anchor_34 __asm__("lineGetDevCapsW");
extern char tapi32_export_anchor_35 __asm__("lineGetDevConfigA");
extern char tapi32_export_anchor_36 __asm__("lineGetDevConfigW");
extern char tapi32_export_anchor_37 __asm__("lineGetIDA");
extern char tapi32_export_anchor_38 __asm__("lineGetIDW");
extern char tapi32_export_anchor_39 __asm__("lineGetIconA");
extern char tapi32_export_anchor_40 __asm__("lineGetIconW");
extern char tapi32_export_anchor_41 __asm__("lineGetLineDevStatusA");
extern char tapi32_export_anchor_42 __asm__("lineGetMessage");
extern char tapi32_export_anchor_43 __asm__("lineGetNewCalls");
extern char tapi32_export_anchor_44 __asm__("lineGetNumRings");
extern char tapi32_export_anchor_45 __asm__("lineGetProviderListA");
extern char tapi32_export_anchor_46 __asm__("lineGetProviderListW");
extern char tapi32_export_anchor_47 __asm__("lineGetRequestA");
extern char tapi32_export_anchor_48 __asm__("lineGetStatusMessages");
extern char tapi32_export_anchor_49 __asm__("lineGetTranslateCapsA");
extern char tapi32_export_anchor_50 __asm__("lineGetTranslateCapsW");
extern char tapi32_export_anchor_51 __asm__("lineHandoffA");
extern char tapi32_export_anchor_52 __asm__("lineHold");
extern char tapi32_export_anchor_53 __asm__("lineInitialize");
extern char tapi32_export_anchor_54 __asm__("lineInitializeExA");
extern char tapi32_export_anchor_55 __asm__("lineInitializeExW");
extern char tapi32_export_anchor_56 __asm__("lineMakeCallA");
extern char tapi32_export_anchor_57 __asm__("lineMakeCallW");
extern char tapi32_export_anchor_58 __asm__("lineMonitorDigits");
extern char tapi32_export_anchor_59 __asm__("lineMonitorMedia");
extern char tapi32_export_anchor_60 __asm__("lineMonitorTones");
extern char tapi32_export_anchor_61 __asm__("lineNegotiateAPIVersion");
extern char tapi32_export_anchor_62 __asm__("lineNegotiateExtVersion");
extern char tapi32_export_anchor_63 __asm__("lineOpenA");
extern char tapi32_export_anchor_64 __asm__("lineOpenW");
extern char tapi32_export_anchor_65 __asm__("lineParkA");
extern char tapi32_export_anchor_66 __asm__("linePickupA");
extern char tapi32_export_anchor_67 __asm__("linePrepareAddToConferenceA");
extern char tapi32_export_anchor_68 __asm__("lineRedirectA");
extern char tapi32_export_anchor_69 __asm__("lineRegisterRequestRecipient");
extern char tapi32_export_anchor_70 __asm__("lineReleaseUserUserInfo");
extern char tapi32_export_anchor_71 __asm__("lineRemoveFromConference");
extern char tapi32_export_anchor_72 __asm__("lineRemoveProvider");
extern char tapi32_export_anchor_73 __asm__("lineSecureCall");
extern char tapi32_export_anchor_74 __asm__("lineSendUserUserInfo");
extern char tapi32_export_anchor_75 __asm__("lineSetAppPriorityA");
extern char tapi32_export_anchor_76 __asm__("lineSetAppSpecific");
extern char tapi32_export_anchor_77 __asm__("lineSetCallParams");
extern char tapi32_export_anchor_78 __asm__("lineSetCallPrivilege");
extern char tapi32_export_anchor_79 __asm__("lineSetCurrentLocation");
extern char tapi32_export_anchor_80 __asm__("lineSetDevConfigA");
extern char tapi32_export_anchor_81 __asm__("lineSetDevConfigW");
extern char tapi32_export_anchor_82 __asm__("lineSetMediaControl");
extern char tapi32_export_anchor_83 __asm__("lineSetMediaMode");
extern char tapi32_export_anchor_84 __asm__("lineSetNumRings");
extern char tapi32_export_anchor_85 __asm__("lineSetStatusMessages");
extern char tapi32_export_anchor_86 __asm__("lineSetTerminal");
extern char tapi32_export_anchor_87 __asm__("lineSetTollListA");
extern char tapi32_export_anchor_88 __asm__("lineSetupConferenceA");
extern char tapi32_export_anchor_89 __asm__("lineSetupTransferA");
extern char tapi32_export_anchor_90 __asm__("lineShutdown");
extern char tapi32_export_anchor_91 __asm__("lineSwapHold");
extern char tapi32_export_anchor_92 __asm__("lineTranslateAddressA");
extern char tapi32_export_anchor_93 __asm__("lineTranslateAddressW");
extern char tapi32_export_anchor_94 __asm__("lineTranslateDialogA");
extern char tapi32_export_anchor_95 __asm__("lineTranslateDialogW");
extern char tapi32_export_anchor_96 __asm__("lineUncompleteCall");
extern char tapi32_export_anchor_97 __asm__("lineUnhold");
extern char tapi32_export_anchor_98 __asm__("lineUnparkA");
extern char tapi32_export_anchor_99 __asm__("phoneClose");
extern char tapi32_export_anchor_100 __asm__("phoneConfigDialogA");
extern char tapi32_export_anchor_101 __asm__("phoneDevSpecific");
extern char tapi32_export_anchor_102 __asm__("phoneGetButtonInfoA");
extern char tapi32_export_anchor_103 __asm__("phoneGetData");
extern char tapi32_export_anchor_104 __asm__("phoneGetDevCapsA");
extern char tapi32_export_anchor_105 __asm__("phoneGetDisplay");
extern char tapi32_export_anchor_106 __asm__("phoneGetGain");
extern char tapi32_export_anchor_107 __asm__("phoneGetHookSwitch");
extern char tapi32_export_anchor_108 __asm__("phoneGetIDA");
extern char tapi32_export_anchor_109 __asm__("phoneGetIconA");
extern char tapi32_export_anchor_110 __asm__("phoneGetLamp");
extern char tapi32_export_anchor_111 __asm__("phoneGetMessage");
extern char tapi32_export_anchor_112 __asm__("phoneGetRing");
extern char tapi32_export_anchor_113 __asm__("phoneGetStatusA");
extern char tapi32_export_anchor_114 __asm__("phoneGetStatusMessages");
extern char tapi32_export_anchor_115 __asm__("phoneGetVolume");
extern char tapi32_export_anchor_116 __asm__("phoneInitialize");
extern char tapi32_export_anchor_117 __asm__("phoneInitializeExA");
extern char tapi32_export_anchor_118 __asm__("phoneInitializeExW");
extern char tapi32_export_anchor_119 __asm__("phoneNegotiateAPIVersion");
extern char tapi32_export_anchor_120 __asm__("phoneNegotiateExtVersion");
extern char tapi32_export_anchor_121 __asm__("phoneOpen");
extern char tapi32_export_anchor_122 __asm__("phoneSetButtonInfoA");
extern char tapi32_export_anchor_123 __asm__("phoneSetData");
extern char tapi32_export_anchor_124 __asm__("phoneSetDisplay");
extern char tapi32_export_anchor_125 __asm__("phoneSetGain");
extern char tapi32_export_anchor_126 __asm__("phoneSetHookSwitch");
extern char tapi32_export_anchor_127 __asm__("phoneSetLamp");
extern char tapi32_export_anchor_128 __asm__("phoneSetRing");
extern char tapi32_export_anchor_129 __asm__("phoneSetStatusMessages");
extern char tapi32_export_anchor_130 __asm__("phoneSetVolume");
extern char tapi32_export_anchor_131 __asm__("phoneShutdown");
extern char tapi32_export_anchor_132 __asm__("tapiGetLocationInfoA");
extern char tapi32_export_anchor_133 __asm__("tapiGetLocationInfoW");
extern char tapi32_export_anchor_134 __asm__("tapiRequestMakeCallA");
__attribute__((used)) static const void *const tapi32_export_anchors[] = {
    &tapi32_export_anchor_0,
    &tapi32_export_anchor_1,
    &tapi32_export_anchor_2,
    &tapi32_export_anchor_3,
    &tapi32_export_anchor_4,
    &tapi32_export_anchor_5,
    &tapi32_export_anchor_6,
    &tapi32_export_anchor_7,
    &tapi32_export_anchor_8,
    &tapi32_export_anchor_9,
    &tapi32_export_anchor_10,
    &tapi32_export_anchor_11,
    &tapi32_export_anchor_12,
    &tapi32_export_anchor_13,
    &tapi32_export_anchor_14,
    &tapi32_export_anchor_15,
    &tapi32_export_anchor_16,
    &tapi32_export_anchor_17,
    &tapi32_export_anchor_18,
    &tapi32_export_anchor_19,
    &tapi32_export_anchor_20,
    &tapi32_export_anchor_21,
    &tapi32_export_anchor_22,
    &tapi32_export_anchor_23,
    &tapi32_export_anchor_24,
    &tapi32_export_anchor_25,
    &tapi32_export_anchor_26,
    &tapi32_export_anchor_27,
    &tapi32_export_anchor_28,
    &tapi32_export_anchor_29,
    &tapi32_export_anchor_30,
    &tapi32_export_anchor_31,
    &tapi32_export_anchor_32,
    &tapi32_export_anchor_33,
    &tapi32_export_anchor_34,
    &tapi32_export_anchor_35,
    &tapi32_export_anchor_36,
    &tapi32_export_anchor_37,
    &tapi32_export_anchor_38,
    &tapi32_export_anchor_39,
    &tapi32_export_anchor_40,
    &tapi32_export_anchor_41,
    &tapi32_export_anchor_42,
    &tapi32_export_anchor_43,
    &tapi32_export_anchor_44,
    &tapi32_export_anchor_45,
    &tapi32_export_anchor_46,
    &tapi32_export_anchor_47,
    &tapi32_export_anchor_48,
    &tapi32_export_anchor_49,
    &tapi32_export_anchor_50,
    &tapi32_export_anchor_51,
    &tapi32_export_anchor_52,
    &tapi32_export_anchor_53,
    &tapi32_export_anchor_54,
    &tapi32_export_anchor_55,
    &tapi32_export_anchor_56,
    &tapi32_export_anchor_57,
    &tapi32_export_anchor_58,
    &tapi32_export_anchor_59,
    &tapi32_export_anchor_60,
    &tapi32_export_anchor_61,
    &tapi32_export_anchor_62,
    &tapi32_export_anchor_63,
    &tapi32_export_anchor_64,
    &tapi32_export_anchor_65,
    &tapi32_export_anchor_66,
    &tapi32_export_anchor_67,
    &tapi32_export_anchor_68,
    &tapi32_export_anchor_69,
    &tapi32_export_anchor_70,
    &tapi32_export_anchor_71,
    &tapi32_export_anchor_72,
    &tapi32_export_anchor_73,
    &tapi32_export_anchor_74,
    &tapi32_export_anchor_75,
    &tapi32_export_anchor_76,
    &tapi32_export_anchor_77,
    &tapi32_export_anchor_78,
    &tapi32_export_anchor_79,
    &tapi32_export_anchor_80,
    &tapi32_export_anchor_81,
    &tapi32_export_anchor_82,
    &tapi32_export_anchor_83,
    &tapi32_export_anchor_84,
    &tapi32_export_anchor_85,
    &tapi32_export_anchor_86,
    &tapi32_export_anchor_87,
    &tapi32_export_anchor_88,
    &tapi32_export_anchor_89,
    &tapi32_export_anchor_90,
    &tapi32_export_anchor_91,
    &tapi32_export_anchor_92,
    &tapi32_export_anchor_93,
    &tapi32_export_anchor_94,
    &tapi32_export_anchor_95,
    &tapi32_export_anchor_96,
    &tapi32_export_anchor_97,
    &tapi32_export_anchor_98,
    &tapi32_export_anchor_99,
    &tapi32_export_anchor_100,
    &tapi32_export_anchor_101,
    &tapi32_export_anchor_102,
    &tapi32_export_anchor_103,
    &tapi32_export_anchor_104,
    &tapi32_export_anchor_105,
    &tapi32_export_anchor_106,
    &tapi32_export_anchor_107,
    &tapi32_export_anchor_108,
    &tapi32_export_anchor_109,
    &tapi32_export_anchor_110,
    &tapi32_export_anchor_111,
    &tapi32_export_anchor_112,
    &tapi32_export_anchor_113,
    &tapi32_export_anchor_114,
    &tapi32_export_anchor_115,
    &tapi32_export_anchor_116,
    &tapi32_export_anchor_117,
    &tapi32_export_anchor_118,
    &tapi32_export_anchor_119,
    &tapi32_export_anchor_120,
    &tapi32_export_anchor_121,
    &tapi32_export_anchor_122,
    &tapi32_export_anchor_123,
    &tapi32_export_anchor_124,
    &tapi32_export_anchor_125,
    &tapi32_export_anchor_126,
    &tapi32_export_anchor_127,
    &tapi32_export_anchor_128,
    &tapi32_export_anchor_129,
    &tapi32_export_anchor_130,
    &tapi32_export_anchor_131,
    &tapi32_export_anchor_132,
    &tapi32_export_anchor_133,
    &tapi32_export_anchor_134,
    0,
};
#elif defined(__aarch64__)
extern char tapi32_export_anchor_0 __asm__("lineAccept");
extern char tapi32_export_anchor_1 __asm__("lineAddProviderA");
extern char tapi32_export_anchor_2 __asm__("lineAddProviderW");
extern char tapi32_export_anchor_3 __asm__("lineAddToConference");
extern char tapi32_export_anchor_4 __asm__("lineAnswer");
extern char tapi32_export_anchor_5 __asm__("lineBlindTransferA");
extern char tapi32_export_anchor_6 __asm__("lineClose");
extern char tapi32_export_anchor_7 __asm__("lineCompleteCall");
extern char tapi32_export_anchor_8 __asm__("lineCompleteTransfer");
extern char tapi32_export_anchor_9 __asm__("lineConfigDialogA");
extern char tapi32_export_anchor_10 __asm__("lineConfigDialogEditA");
extern char tapi32_export_anchor_11 __asm__("lineConfigDialogW");
extern char tapi32_export_anchor_12 __asm__("lineConfigProvider");
extern char tapi32_export_anchor_13 __asm__("lineDeallocateCall");
extern char tapi32_export_anchor_14 __asm__("lineDevSpecific");
extern char tapi32_export_anchor_15 __asm__("lineDevSpecificFeature");
extern char tapi32_export_anchor_16 __asm__("lineDialA");
extern char tapi32_export_anchor_17 __asm__("lineDialW");
extern char tapi32_export_anchor_18 __asm__("lineDrop");
extern char tapi32_export_anchor_19 __asm__("lineForwardA");
extern char tapi32_export_anchor_20 __asm__("lineGatherDigitsA");
extern char tapi32_export_anchor_21 __asm__("lineGenerateDigitsA");
extern char tapi32_export_anchor_22 __asm__("lineGenerateTone");
extern char tapi32_export_anchor_23 __asm__("lineGetAddressCapsA");
extern char tapi32_export_anchor_24 __asm__("lineGetAddressIDA");
extern char tapi32_export_anchor_25 __asm__("lineGetAddressStatusA");
extern char tapi32_export_anchor_26 __asm__("lineGetAppPriorityA");
extern char tapi32_export_anchor_27 __asm__("lineGetCallInfoA");
extern char tapi32_export_anchor_28 __asm__("lineGetCallInfoW");
extern char tapi32_export_anchor_29 __asm__("lineGetCallStatus");
extern char tapi32_export_anchor_30 __asm__("lineGetConfRelatedCalls");
extern char tapi32_export_anchor_31 __asm__("lineGetCountryA");
extern char tapi32_export_anchor_32 __asm__("lineGetCountryW");
extern char tapi32_export_anchor_33 __asm__("lineGetDevCapsA");
extern char tapi32_export_anchor_34 __asm__("lineGetDevCapsW");
extern char tapi32_export_anchor_35 __asm__("lineGetDevConfigA");
extern char tapi32_export_anchor_36 __asm__("lineGetDevConfigW");
extern char tapi32_export_anchor_37 __asm__("lineGetIDA");
extern char tapi32_export_anchor_38 __asm__("lineGetIDW");
extern char tapi32_export_anchor_39 __asm__("lineGetIconA");
extern char tapi32_export_anchor_40 __asm__("lineGetIconW");
extern char tapi32_export_anchor_41 __asm__("lineGetLineDevStatusA");
extern char tapi32_export_anchor_42 __asm__("lineGetMessage");
extern char tapi32_export_anchor_43 __asm__("lineGetNewCalls");
extern char tapi32_export_anchor_44 __asm__("lineGetNumRings");
extern char tapi32_export_anchor_45 __asm__("lineGetProviderListA");
extern char tapi32_export_anchor_46 __asm__("lineGetProviderListW");
extern char tapi32_export_anchor_47 __asm__("lineGetRequestA");
extern char tapi32_export_anchor_48 __asm__("lineGetStatusMessages");
extern char tapi32_export_anchor_49 __asm__("lineGetTranslateCapsA");
extern char tapi32_export_anchor_50 __asm__("lineGetTranslateCapsW");
extern char tapi32_export_anchor_51 __asm__("lineHandoffA");
extern char tapi32_export_anchor_52 __asm__("lineHold");
extern char tapi32_export_anchor_53 __asm__("lineInitialize");
extern char tapi32_export_anchor_54 __asm__("lineInitializeExA");
extern char tapi32_export_anchor_55 __asm__("lineInitializeExW");
extern char tapi32_export_anchor_56 __asm__("lineMakeCallA");
extern char tapi32_export_anchor_57 __asm__("lineMakeCallW");
extern char tapi32_export_anchor_58 __asm__("lineMonitorDigits");
extern char tapi32_export_anchor_59 __asm__("lineMonitorMedia");
extern char tapi32_export_anchor_60 __asm__("lineMonitorTones");
extern char tapi32_export_anchor_61 __asm__("lineNegotiateAPIVersion");
extern char tapi32_export_anchor_62 __asm__("lineNegotiateExtVersion");
extern char tapi32_export_anchor_63 __asm__("lineOpenA");
extern char tapi32_export_anchor_64 __asm__("lineOpenW");
extern char tapi32_export_anchor_65 __asm__("lineParkA");
extern char tapi32_export_anchor_66 __asm__("linePickupA");
extern char tapi32_export_anchor_67 __asm__("linePrepareAddToConferenceA");
extern char tapi32_export_anchor_68 __asm__("lineRedirectA");
extern char tapi32_export_anchor_69 __asm__("lineRegisterRequestRecipient");
extern char tapi32_export_anchor_70 __asm__("lineReleaseUserUserInfo");
extern char tapi32_export_anchor_71 __asm__("lineRemoveFromConference");
extern char tapi32_export_anchor_72 __asm__("lineRemoveProvider");
extern char tapi32_export_anchor_73 __asm__("lineSecureCall");
extern char tapi32_export_anchor_74 __asm__("lineSendUserUserInfo");
extern char tapi32_export_anchor_75 __asm__("lineSetAppPriorityA");
extern char tapi32_export_anchor_76 __asm__("lineSetAppSpecific");
extern char tapi32_export_anchor_77 __asm__("lineSetCallParams");
extern char tapi32_export_anchor_78 __asm__("lineSetCallPrivilege");
extern char tapi32_export_anchor_79 __asm__("lineSetCurrentLocation");
extern char tapi32_export_anchor_80 __asm__("lineSetDevConfigA");
extern char tapi32_export_anchor_81 __asm__("lineSetDevConfigW");
extern char tapi32_export_anchor_82 __asm__("lineSetMediaControl");
extern char tapi32_export_anchor_83 __asm__("lineSetMediaMode");
extern char tapi32_export_anchor_84 __asm__("lineSetNumRings");
extern char tapi32_export_anchor_85 __asm__("lineSetStatusMessages");
extern char tapi32_export_anchor_86 __asm__("lineSetTerminal");
extern char tapi32_export_anchor_87 __asm__("lineSetTollListA");
extern char tapi32_export_anchor_88 __asm__("lineSetupConferenceA");
extern char tapi32_export_anchor_89 __asm__("lineSetupTransferA");
extern char tapi32_export_anchor_90 __asm__("lineShutdown");
extern char tapi32_export_anchor_91 __asm__("lineSwapHold");
extern char tapi32_export_anchor_92 __asm__("lineTranslateAddressA");
extern char tapi32_export_anchor_93 __asm__("lineTranslateAddressW");
extern char tapi32_export_anchor_94 __asm__("lineTranslateDialogA");
extern char tapi32_export_anchor_95 __asm__("lineTranslateDialogW");
extern char tapi32_export_anchor_96 __asm__("lineUncompleteCall");
extern char tapi32_export_anchor_97 __asm__("lineUnhold");
extern char tapi32_export_anchor_98 __asm__("lineUnparkA");
extern char tapi32_export_anchor_99 __asm__("phoneClose");
extern char tapi32_export_anchor_100 __asm__("phoneConfigDialogA");
extern char tapi32_export_anchor_101 __asm__("phoneDevSpecific");
extern char tapi32_export_anchor_102 __asm__("phoneGetButtonInfoA");
extern char tapi32_export_anchor_103 __asm__("phoneGetData");
extern char tapi32_export_anchor_104 __asm__("phoneGetDevCapsA");
extern char tapi32_export_anchor_105 __asm__("phoneGetDisplay");
extern char tapi32_export_anchor_106 __asm__("phoneGetGain");
extern char tapi32_export_anchor_107 __asm__("phoneGetHookSwitch");
extern char tapi32_export_anchor_108 __asm__("phoneGetIDA");
extern char tapi32_export_anchor_109 __asm__("phoneGetIconA");
extern char tapi32_export_anchor_110 __asm__("phoneGetLamp");
extern char tapi32_export_anchor_111 __asm__("phoneGetMessage");
extern char tapi32_export_anchor_112 __asm__("phoneGetRing");
extern char tapi32_export_anchor_113 __asm__("phoneGetStatusA");
extern char tapi32_export_anchor_114 __asm__("phoneGetStatusMessages");
extern char tapi32_export_anchor_115 __asm__("phoneGetVolume");
extern char tapi32_export_anchor_116 __asm__("phoneInitialize");
extern char tapi32_export_anchor_117 __asm__("phoneInitializeExA");
extern char tapi32_export_anchor_118 __asm__("phoneInitializeExW");
extern char tapi32_export_anchor_119 __asm__("phoneNegotiateAPIVersion");
extern char tapi32_export_anchor_120 __asm__("phoneNegotiateExtVersion");
extern char tapi32_export_anchor_121 __asm__("phoneOpen");
extern char tapi32_export_anchor_122 __asm__("phoneSetButtonInfoA");
extern char tapi32_export_anchor_123 __asm__("phoneSetData");
extern char tapi32_export_anchor_124 __asm__("phoneSetDisplay");
extern char tapi32_export_anchor_125 __asm__("phoneSetGain");
extern char tapi32_export_anchor_126 __asm__("phoneSetHookSwitch");
extern char tapi32_export_anchor_127 __asm__("phoneSetLamp");
extern char tapi32_export_anchor_128 __asm__("phoneSetRing");
extern char tapi32_export_anchor_129 __asm__("phoneSetStatusMessages");
extern char tapi32_export_anchor_130 __asm__("phoneSetVolume");
extern char tapi32_export_anchor_131 __asm__("phoneShutdown");
extern char tapi32_export_anchor_132 __asm__("tapiGetLocationInfoA");
extern char tapi32_export_anchor_133 __asm__("tapiGetLocationInfoW");
extern char tapi32_export_anchor_134 __asm__("tapiRequestMakeCallA");
__attribute__((used)) static const void *const tapi32_export_anchors[] = {
    &tapi32_export_anchor_0,
    &tapi32_export_anchor_1,
    &tapi32_export_anchor_2,
    &tapi32_export_anchor_3,
    &tapi32_export_anchor_4,
    &tapi32_export_anchor_5,
    &tapi32_export_anchor_6,
    &tapi32_export_anchor_7,
    &tapi32_export_anchor_8,
    &tapi32_export_anchor_9,
    &tapi32_export_anchor_10,
    &tapi32_export_anchor_11,
    &tapi32_export_anchor_12,
    &tapi32_export_anchor_13,
    &tapi32_export_anchor_14,
    &tapi32_export_anchor_15,
    &tapi32_export_anchor_16,
    &tapi32_export_anchor_17,
    &tapi32_export_anchor_18,
    &tapi32_export_anchor_19,
    &tapi32_export_anchor_20,
    &tapi32_export_anchor_21,
    &tapi32_export_anchor_22,
    &tapi32_export_anchor_23,
    &tapi32_export_anchor_24,
    &tapi32_export_anchor_25,
    &tapi32_export_anchor_26,
    &tapi32_export_anchor_27,
    &tapi32_export_anchor_28,
    &tapi32_export_anchor_29,
    &tapi32_export_anchor_30,
    &tapi32_export_anchor_31,
    &tapi32_export_anchor_32,
    &tapi32_export_anchor_33,
    &tapi32_export_anchor_34,
    &tapi32_export_anchor_35,
    &tapi32_export_anchor_36,
    &tapi32_export_anchor_37,
    &tapi32_export_anchor_38,
    &tapi32_export_anchor_39,
    &tapi32_export_anchor_40,
    &tapi32_export_anchor_41,
    &tapi32_export_anchor_42,
    &tapi32_export_anchor_43,
    &tapi32_export_anchor_44,
    &tapi32_export_anchor_45,
    &tapi32_export_anchor_46,
    &tapi32_export_anchor_47,
    &tapi32_export_anchor_48,
    &tapi32_export_anchor_49,
    &tapi32_export_anchor_50,
    &tapi32_export_anchor_51,
    &tapi32_export_anchor_52,
    &tapi32_export_anchor_53,
    &tapi32_export_anchor_54,
    &tapi32_export_anchor_55,
    &tapi32_export_anchor_56,
    &tapi32_export_anchor_57,
    &tapi32_export_anchor_58,
    &tapi32_export_anchor_59,
    &tapi32_export_anchor_60,
    &tapi32_export_anchor_61,
    &tapi32_export_anchor_62,
    &tapi32_export_anchor_63,
    &tapi32_export_anchor_64,
    &tapi32_export_anchor_65,
    &tapi32_export_anchor_66,
    &tapi32_export_anchor_67,
    &tapi32_export_anchor_68,
    &tapi32_export_anchor_69,
    &tapi32_export_anchor_70,
    &tapi32_export_anchor_71,
    &tapi32_export_anchor_72,
    &tapi32_export_anchor_73,
    &tapi32_export_anchor_74,
    &tapi32_export_anchor_75,
    &tapi32_export_anchor_76,
    &tapi32_export_anchor_77,
    &tapi32_export_anchor_78,
    &tapi32_export_anchor_79,
    &tapi32_export_anchor_80,
    &tapi32_export_anchor_81,
    &tapi32_export_anchor_82,
    &tapi32_export_anchor_83,
    &tapi32_export_anchor_84,
    &tapi32_export_anchor_85,
    &tapi32_export_anchor_86,
    &tapi32_export_anchor_87,
    &tapi32_export_anchor_88,
    &tapi32_export_anchor_89,
    &tapi32_export_anchor_90,
    &tapi32_export_anchor_91,
    &tapi32_export_anchor_92,
    &tapi32_export_anchor_93,
    &tapi32_export_anchor_94,
    &tapi32_export_anchor_95,
    &tapi32_export_anchor_96,
    &tapi32_export_anchor_97,
    &tapi32_export_anchor_98,
    &tapi32_export_anchor_99,
    &tapi32_export_anchor_100,
    &tapi32_export_anchor_101,
    &tapi32_export_anchor_102,
    &tapi32_export_anchor_103,
    &tapi32_export_anchor_104,
    &tapi32_export_anchor_105,
    &tapi32_export_anchor_106,
    &tapi32_export_anchor_107,
    &tapi32_export_anchor_108,
    &tapi32_export_anchor_109,
    &tapi32_export_anchor_110,
    &tapi32_export_anchor_111,
    &tapi32_export_anchor_112,
    &tapi32_export_anchor_113,
    &tapi32_export_anchor_114,
    &tapi32_export_anchor_115,
    &tapi32_export_anchor_116,
    &tapi32_export_anchor_117,
    &tapi32_export_anchor_118,
    &tapi32_export_anchor_119,
    &tapi32_export_anchor_120,
    &tapi32_export_anchor_121,
    &tapi32_export_anchor_122,
    &tapi32_export_anchor_123,
    &tapi32_export_anchor_124,
    &tapi32_export_anchor_125,
    &tapi32_export_anchor_126,
    &tapi32_export_anchor_127,
    &tapi32_export_anchor_128,
    &tapi32_export_anchor_129,
    &tapi32_export_anchor_130,
    &tapi32_export_anchor_131,
    &tapi32_export_anchor_132,
    &tapi32_export_anchor_133,
    &tapi32_export_anchor_134,
    0,
};
#endif
