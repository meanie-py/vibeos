/* winscard is Rust (sdk/lib/rust/winscard-rust); a CMake target needs one TU. */
typedef int winscard_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char winscard_export_anchor_0 __asm__("_SCardAccessStartedEvent@0");
extern char winscard_export_anchor_1 __asm__("_SCardAddReaderToGroupA@12");
extern char winscard_export_anchor_2 __asm__("_SCardAddReaderToGroupW@12");
extern char winscard_export_anchor_3 __asm__("_SCardBeginTransaction@4");
extern char winscard_export_anchor_4 __asm__("_SCardCancel@4");
extern char winscard_export_anchor_5 __asm__("_SCardConnectA@24");
extern char winscard_export_anchor_6 __asm__("_SCardConnectW@24");
extern char winscard_export_anchor_7 __asm__("_SCardControl@28");
extern char winscard_export_anchor_8 __asm__("_SCardDisconnect@8");
extern char winscard_export_anchor_9 __asm__("_SCardEndTransaction@8");
extern char winscard_export_anchor_10 __asm__("_SCardEstablishContext@16");
extern char winscard_export_anchor_11 __asm__("_SCardForgetCardTypeA@8");
extern char winscard_export_anchor_12 __asm__("_SCardForgetCardTypeW@8");
extern char winscard_export_anchor_13 __asm__("_SCardForgetReaderA@8");
extern char winscard_export_anchor_14 __asm__("_SCardForgetReaderGroupA@8");
extern char winscard_export_anchor_15 __asm__("_SCardForgetReaderGroupW@8");
extern char winscard_export_anchor_16 __asm__("_SCardForgetReaderW@8");
extern char winscard_export_anchor_17 __asm__("_SCardFreeMemory@8");
extern char winscard_export_anchor_18 __asm__("_SCardGetAttrib@16");
extern char winscard_export_anchor_19 __asm__("_SCardGetCardTypeProviderNameA@20");
extern char winscard_export_anchor_20 __asm__("_SCardGetCardTypeProviderNameW@20");
extern char winscard_export_anchor_21 __asm__("_SCardGetProviderIdA@12");
extern char winscard_export_anchor_22 __asm__("_SCardGetProviderIdW@12");
extern char winscard_export_anchor_23 __asm__("_SCardGetStatusChangeA@16");
extern char winscard_export_anchor_24 __asm__("_SCardGetStatusChangeW@16");
extern char winscard_export_anchor_25 __asm__("_SCardIntroduceCardTypeA@32");
extern char winscard_export_anchor_26 __asm__("_SCardIntroduceCardTypeW@32");
extern char winscard_export_anchor_27 __asm__("_SCardIntroduceReaderA@12");
extern char winscard_export_anchor_28 __asm__("_SCardIntroduceReaderGroupA@8");
extern char winscard_export_anchor_29 __asm__("_SCardIntroduceReaderGroupW@8");
extern char winscard_export_anchor_30 __asm__("_SCardIntroduceReaderW@12");
extern char winscard_export_anchor_31 __asm__("_SCardIsValidContext@4");
extern char winscard_export_anchor_32 __asm__("_SCardListCardsA@24");
extern char winscard_export_anchor_33 __asm__("_SCardListCardsW@24");
extern char winscard_export_anchor_34 __asm__("_SCardListInterfacesA@16");
extern char winscard_export_anchor_35 __asm__("_SCardListInterfacesW@16");
extern char winscard_export_anchor_36 __asm__("_SCardListReaderGroupsA@12");
extern char winscard_export_anchor_37 __asm__("_SCardListReaderGroupsW@12");
extern char winscard_export_anchor_38 __asm__("_SCardListReadersA@16");
extern char winscard_export_anchor_39 __asm__("_SCardListReadersW@16");
extern char winscard_export_anchor_40 __asm__("_SCardLocateCardsA@16");
extern char winscard_export_anchor_41 __asm__("_SCardLocateCardsByATRA@20");
extern char winscard_export_anchor_42 __asm__("_SCardLocateCardsByATRW@20");
extern char winscard_export_anchor_43 __asm__("_SCardLocateCardsW@16");
extern char winscard_export_anchor_44 __asm__("_SCardReconnect@20");
extern char winscard_export_anchor_45 __asm__("_SCardReleaseContext@4");
extern char winscard_export_anchor_46 __asm__("_SCardReleaseStartedEvent@0");
extern char winscard_export_anchor_47 __asm__("_SCardRemoveReaderFromGroupA@12");
extern char winscard_export_anchor_48 __asm__("_SCardRemoveReaderFromGroupW@12");
extern char winscard_export_anchor_49 __asm__("_SCardSetAttrib@16");
extern char winscard_export_anchor_50 __asm__("_SCardSetCardTypeProviderNameA@16");
extern char winscard_export_anchor_51 __asm__("_SCardSetCardTypeProviderNameW@16");
extern char winscard_export_anchor_52 __asm__("_SCardState@20");
extern char winscard_export_anchor_53 __asm__("_SCardStatusA@28");
extern char winscard_export_anchor_54 __asm__("_SCardStatusW@28");
extern char winscard_export_anchor_55 __asm__("_SCardTransmit@28");
__attribute__((used)) static const void *const winscard_export_anchors[] = {
    &winscard_export_anchor_0,
    &winscard_export_anchor_1,
    &winscard_export_anchor_2,
    &winscard_export_anchor_3,
    &winscard_export_anchor_4,
    &winscard_export_anchor_5,
    &winscard_export_anchor_6,
    &winscard_export_anchor_7,
    &winscard_export_anchor_8,
    &winscard_export_anchor_9,
    &winscard_export_anchor_10,
    &winscard_export_anchor_11,
    &winscard_export_anchor_12,
    &winscard_export_anchor_13,
    &winscard_export_anchor_14,
    &winscard_export_anchor_15,
    &winscard_export_anchor_16,
    &winscard_export_anchor_17,
    &winscard_export_anchor_18,
    &winscard_export_anchor_19,
    &winscard_export_anchor_20,
    &winscard_export_anchor_21,
    &winscard_export_anchor_22,
    &winscard_export_anchor_23,
    &winscard_export_anchor_24,
    &winscard_export_anchor_25,
    &winscard_export_anchor_26,
    &winscard_export_anchor_27,
    &winscard_export_anchor_28,
    &winscard_export_anchor_29,
    &winscard_export_anchor_30,
    &winscard_export_anchor_31,
    &winscard_export_anchor_32,
    &winscard_export_anchor_33,
    &winscard_export_anchor_34,
    &winscard_export_anchor_35,
    &winscard_export_anchor_36,
    &winscard_export_anchor_37,
    &winscard_export_anchor_38,
    &winscard_export_anchor_39,
    &winscard_export_anchor_40,
    &winscard_export_anchor_41,
    &winscard_export_anchor_42,
    &winscard_export_anchor_43,
    &winscard_export_anchor_44,
    &winscard_export_anchor_45,
    &winscard_export_anchor_46,
    &winscard_export_anchor_47,
    &winscard_export_anchor_48,
    &winscard_export_anchor_49,
    &winscard_export_anchor_50,
    &winscard_export_anchor_51,
    &winscard_export_anchor_52,
    &winscard_export_anchor_53,
    &winscard_export_anchor_54,
    &winscard_export_anchor_55,
    0,
};
#elif defined(__x86_64__)
extern char winscard_export_anchor_0 __asm__("SCardAccessStartedEvent");
extern char winscard_export_anchor_1 __asm__("SCardAddReaderToGroupA");
extern char winscard_export_anchor_2 __asm__("SCardAddReaderToGroupW");
extern char winscard_export_anchor_3 __asm__("SCardBeginTransaction");
extern char winscard_export_anchor_4 __asm__("SCardCancel");
extern char winscard_export_anchor_5 __asm__("SCardConnectA");
extern char winscard_export_anchor_6 __asm__("SCardConnectW");
extern char winscard_export_anchor_7 __asm__("SCardControl");
extern char winscard_export_anchor_8 __asm__("SCardDisconnect");
extern char winscard_export_anchor_9 __asm__("SCardEndTransaction");
extern char winscard_export_anchor_10 __asm__("SCardEstablishContext");
extern char winscard_export_anchor_11 __asm__("SCardForgetCardTypeA");
extern char winscard_export_anchor_12 __asm__("SCardForgetCardTypeW");
extern char winscard_export_anchor_13 __asm__("SCardForgetReaderA");
extern char winscard_export_anchor_14 __asm__("SCardForgetReaderGroupA");
extern char winscard_export_anchor_15 __asm__("SCardForgetReaderGroupW");
extern char winscard_export_anchor_16 __asm__("SCardForgetReaderW");
extern char winscard_export_anchor_17 __asm__("SCardFreeMemory");
extern char winscard_export_anchor_18 __asm__("SCardGetAttrib");
extern char winscard_export_anchor_19 __asm__("SCardGetCardTypeProviderNameA");
extern char winscard_export_anchor_20 __asm__("SCardGetCardTypeProviderNameW");
extern char winscard_export_anchor_21 __asm__("SCardGetProviderIdA");
extern char winscard_export_anchor_22 __asm__("SCardGetProviderIdW");
extern char winscard_export_anchor_23 __asm__("SCardGetStatusChangeA");
extern char winscard_export_anchor_24 __asm__("SCardGetStatusChangeW");
extern char winscard_export_anchor_25 __asm__("SCardIntroduceCardTypeA");
extern char winscard_export_anchor_26 __asm__("SCardIntroduceCardTypeW");
extern char winscard_export_anchor_27 __asm__("SCardIntroduceReaderA");
extern char winscard_export_anchor_28 __asm__("SCardIntroduceReaderGroupA");
extern char winscard_export_anchor_29 __asm__("SCardIntroduceReaderGroupW");
extern char winscard_export_anchor_30 __asm__("SCardIntroduceReaderW");
extern char winscard_export_anchor_31 __asm__("SCardIsValidContext");
extern char winscard_export_anchor_32 __asm__("SCardListCardsA");
extern char winscard_export_anchor_33 __asm__("SCardListCardsW");
extern char winscard_export_anchor_34 __asm__("SCardListInterfacesA");
extern char winscard_export_anchor_35 __asm__("SCardListInterfacesW");
extern char winscard_export_anchor_36 __asm__("SCardListReaderGroupsA");
extern char winscard_export_anchor_37 __asm__("SCardListReaderGroupsW");
extern char winscard_export_anchor_38 __asm__("SCardListReadersA");
extern char winscard_export_anchor_39 __asm__("SCardListReadersW");
extern char winscard_export_anchor_40 __asm__("SCardLocateCardsA");
extern char winscard_export_anchor_41 __asm__("SCardLocateCardsByATRA");
extern char winscard_export_anchor_42 __asm__("SCardLocateCardsByATRW");
extern char winscard_export_anchor_43 __asm__("SCardLocateCardsW");
extern char winscard_export_anchor_44 __asm__("SCardReconnect");
extern char winscard_export_anchor_45 __asm__("SCardReleaseContext");
extern char winscard_export_anchor_46 __asm__("SCardReleaseStartedEvent");
extern char winscard_export_anchor_47 __asm__("SCardRemoveReaderFromGroupA");
extern char winscard_export_anchor_48 __asm__("SCardRemoveReaderFromGroupW");
extern char winscard_export_anchor_49 __asm__("SCardSetAttrib");
extern char winscard_export_anchor_50 __asm__("SCardSetCardTypeProviderNameA");
extern char winscard_export_anchor_51 __asm__("SCardSetCardTypeProviderNameW");
extern char winscard_export_anchor_52 __asm__("SCardState");
extern char winscard_export_anchor_53 __asm__("SCardStatusA");
extern char winscard_export_anchor_54 __asm__("SCardStatusW");
extern char winscard_export_anchor_55 __asm__("SCardTransmit");
__attribute__((used)) static const void *const winscard_export_anchors[] = {
    &winscard_export_anchor_0,
    &winscard_export_anchor_1,
    &winscard_export_anchor_2,
    &winscard_export_anchor_3,
    &winscard_export_anchor_4,
    &winscard_export_anchor_5,
    &winscard_export_anchor_6,
    &winscard_export_anchor_7,
    &winscard_export_anchor_8,
    &winscard_export_anchor_9,
    &winscard_export_anchor_10,
    &winscard_export_anchor_11,
    &winscard_export_anchor_12,
    &winscard_export_anchor_13,
    &winscard_export_anchor_14,
    &winscard_export_anchor_15,
    &winscard_export_anchor_16,
    &winscard_export_anchor_17,
    &winscard_export_anchor_18,
    &winscard_export_anchor_19,
    &winscard_export_anchor_20,
    &winscard_export_anchor_21,
    &winscard_export_anchor_22,
    &winscard_export_anchor_23,
    &winscard_export_anchor_24,
    &winscard_export_anchor_25,
    &winscard_export_anchor_26,
    &winscard_export_anchor_27,
    &winscard_export_anchor_28,
    &winscard_export_anchor_29,
    &winscard_export_anchor_30,
    &winscard_export_anchor_31,
    &winscard_export_anchor_32,
    &winscard_export_anchor_33,
    &winscard_export_anchor_34,
    &winscard_export_anchor_35,
    &winscard_export_anchor_36,
    &winscard_export_anchor_37,
    &winscard_export_anchor_38,
    &winscard_export_anchor_39,
    &winscard_export_anchor_40,
    &winscard_export_anchor_41,
    &winscard_export_anchor_42,
    &winscard_export_anchor_43,
    &winscard_export_anchor_44,
    &winscard_export_anchor_45,
    &winscard_export_anchor_46,
    &winscard_export_anchor_47,
    &winscard_export_anchor_48,
    &winscard_export_anchor_49,
    &winscard_export_anchor_50,
    &winscard_export_anchor_51,
    &winscard_export_anchor_52,
    &winscard_export_anchor_53,
    &winscard_export_anchor_54,
    &winscard_export_anchor_55,
    0,
};
#elif defined(__aarch64__)
extern char winscard_export_anchor_0 __asm__("SCardAccessStartedEvent");
extern char winscard_export_anchor_1 __asm__("SCardAddReaderToGroupA");
extern char winscard_export_anchor_2 __asm__("SCardAddReaderToGroupW");
extern char winscard_export_anchor_3 __asm__("SCardBeginTransaction");
extern char winscard_export_anchor_4 __asm__("SCardCancel");
extern char winscard_export_anchor_5 __asm__("SCardConnectA");
extern char winscard_export_anchor_6 __asm__("SCardConnectW");
extern char winscard_export_anchor_7 __asm__("SCardControl");
extern char winscard_export_anchor_8 __asm__("SCardDisconnect");
extern char winscard_export_anchor_9 __asm__("SCardEndTransaction");
extern char winscard_export_anchor_10 __asm__("SCardEstablishContext");
extern char winscard_export_anchor_11 __asm__("SCardForgetCardTypeA");
extern char winscard_export_anchor_12 __asm__("SCardForgetCardTypeW");
extern char winscard_export_anchor_13 __asm__("SCardForgetReaderA");
extern char winscard_export_anchor_14 __asm__("SCardForgetReaderGroupA");
extern char winscard_export_anchor_15 __asm__("SCardForgetReaderGroupW");
extern char winscard_export_anchor_16 __asm__("SCardForgetReaderW");
extern char winscard_export_anchor_17 __asm__("SCardFreeMemory");
extern char winscard_export_anchor_18 __asm__("SCardGetAttrib");
extern char winscard_export_anchor_19 __asm__("SCardGetCardTypeProviderNameA");
extern char winscard_export_anchor_20 __asm__("SCardGetCardTypeProviderNameW");
extern char winscard_export_anchor_21 __asm__("SCardGetProviderIdA");
extern char winscard_export_anchor_22 __asm__("SCardGetProviderIdW");
extern char winscard_export_anchor_23 __asm__("SCardGetStatusChangeA");
extern char winscard_export_anchor_24 __asm__("SCardGetStatusChangeW");
extern char winscard_export_anchor_25 __asm__("SCardIntroduceCardTypeA");
extern char winscard_export_anchor_26 __asm__("SCardIntroduceCardTypeW");
extern char winscard_export_anchor_27 __asm__("SCardIntroduceReaderA");
extern char winscard_export_anchor_28 __asm__("SCardIntroduceReaderGroupA");
extern char winscard_export_anchor_29 __asm__("SCardIntroduceReaderGroupW");
extern char winscard_export_anchor_30 __asm__("SCardIntroduceReaderW");
extern char winscard_export_anchor_31 __asm__("SCardIsValidContext");
extern char winscard_export_anchor_32 __asm__("SCardListCardsA");
extern char winscard_export_anchor_33 __asm__("SCardListCardsW");
extern char winscard_export_anchor_34 __asm__("SCardListInterfacesA");
extern char winscard_export_anchor_35 __asm__("SCardListInterfacesW");
extern char winscard_export_anchor_36 __asm__("SCardListReaderGroupsA");
extern char winscard_export_anchor_37 __asm__("SCardListReaderGroupsW");
extern char winscard_export_anchor_38 __asm__("SCardListReadersA");
extern char winscard_export_anchor_39 __asm__("SCardListReadersW");
extern char winscard_export_anchor_40 __asm__("SCardLocateCardsA");
extern char winscard_export_anchor_41 __asm__("SCardLocateCardsByATRA");
extern char winscard_export_anchor_42 __asm__("SCardLocateCardsByATRW");
extern char winscard_export_anchor_43 __asm__("SCardLocateCardsW");
extern char winscard_export_anchor_44 __asm__("SCardReconnect");
extern char winscard_export_anchor_45 __asm__("SCardReleaseContext");
extern char winscard_export_anchor_46 __asm__("SCardReleaseStartedEvent");
extern char winscard_export_anchor_47 __asm__("SCardRemoveReaderFromGroupA");
extern char winscard_export_anchor_48 __asm__("SCardRemoveReaderFromGroupW");
extern char winscard_export_anchor_49 __asm__("SCardSetAttrib");
extern char winscard_export_anchor_50 __asm__("SCardSetCardTypeProviderNameA");
extern char winscard_export_anchor_51 __asm__("SCardSetCardTypeProviderNameW");
extern char winscard_export_anchor_52 __asm__("SCardState");
extern char winscard_export_anchor_53 __asm__("SCardStatusA");
extern char winscard_export_anchor_54 __asm__("SCardStatusW");
extern char winscard_export_anchor_55 __asm__("SCardTransmit");
__attribute__((used)) static const void *const winscard_export_anchors[] = {
    &winscard_export_anchor_0,
    &winscard_export_anchor_1,
    &winscard_export_anchor_2,
    &winscard_export_anchor_3,
    &winscard_export_anchor_4,
    &winscard_export_anchor_5,
    &winscard_export_anchor_6,
    &winscard_export_anchor_7,
    &winscard_export_anchor_8,
    &winscard_export_anchor_9,
    &winscard_export_anchor_10,
    &winscard_export_anchor_11,
    &winscard_export_anchor_12,
    &winscard_export_anchor_13,
    &winscard_export_anchor_14,
    &winscard_export_anchor_15,
    &winscard_export_anchor_16,
    &winscard_export_anchor_17,
    &winscard_export_anchor_18,
    &winscard_export_anchor_19,
    &winscard_export_anchor_20,
    &winscard_export_anchor_21,
    &winscard_export_anchor_22,
    &winscard_export_anchor_23,
    &winscard_export_anchor_24,
    &winscard_export_anchor_25,
    &winscard_export_anchor_26,
    &winscard_export_anchor_27,
    &winscard_export_anchor_28,
    &winscard_export_anchor_29,
    &winscard_export_anchor_30,
    &winscard_export_anchor_31,
    &winscard_export_anchor_32,
    &winscard_export_anchor_33,
    &winscard_export_anchor_34,
    &winscard_export_anchor_35,
    &winscard_export_anchor_36,
    &winscard_export_anchor_37,
    &winscard_export_anchor_38,
    &winscard_export_anchor_39,
    &winscard_export_anchor_40,
    &winscard_export_anchor_41,
    &winscard_export_anchor_42,
    &winscard_export_anchor_43,
    &winscard_export_anchor_44,
    &winscard_export_anchor_45,
    &winscard_export_anchor_46,
    &winscard_export_anchor_47,
    &winscard_export_anchor_48,
    &winscard_export_anchor_49,
    &winscard_export_anchor_50,
    &winscard_export_anchor_51,
    &winscard_export_anchor_52,
    &winscard_export_anchor_53,
    &winscard_export_anchor_54,
    &winscard_export_anchor_55,
    0,
};
#endif
