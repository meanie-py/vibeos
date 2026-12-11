/* msacm32 is Rust (sdk/lib/rust/msacm32-rust); a CMake target needs one TU. */
typedef int msacm32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char msacm32_export_anchor_0 __asm__("_PCM_DriverProc@20");
extern char msacm32_export_anchor_1 __asm__("_acmDriverAddA@20");
extern char msacm32_export_anchor_2 __asm__("_acmDriverAddW@20");
extern char msacm32_export_anchor_3 __asm__("_acmDriverClose@8");
extern char msacm32_export_anchor_4 __asm__("_acmDriverDetailsA@12");
extern char msacm32_export_anchor_5 __asm__("_acmDriverDetailsW@12");
extern char msacm32_export_anchor_6 __asm__("_acmDriverEnum@12");
extern char msacm32_export_anchor_7 __asm__("_acmDriverID@12");
extern char msacm32_export_anchor_8 __asm__("_acmDriverMessage@16");
extern char msacm32_export_anchor_9 __asm__("_acmDriverOpen@12");
extern char msacm32_export_anchor_10 __asm__("_acmDriverPriority@12");
extern char msacm32_export_anchor_11 __asm__("_acmDriverRemove@8");
extern char msacm32_export_anchor_12 __asm__("_acmFilterChooseA@4");
extern char msacm32_export_anchor_13 __asm__("_acmFilterChooseW@4");
extern char msacm32_export_anchor_14 __asm__("_acmFilterDetailsA@12");
extern char msacm32_export_anchor_15 __asm__("_acmFilterDetailsW@12");
extern char msacm32_export_anchor_16 __asm__("_acmFilterEnumA@20");
extern char msacm32_export_anchor_17 __asm__("_acmFilterEnumW@20");
extern char msacm32_export_anchor_18 __asm__("_acmFilterTagDetailsA@12");
extern char msacm32_export_anchor_19 __asm__("_acmFilterTagDetailsW@12");
extern char msacm32_export_anchor_20 __asm__("_acmFilterTagEnumA@20");
extern char msacm32_export_anchor_21 __asm__("_acmFilterTagEnumW@20");
extern char msacm32_export_anchor_22 __asm__("_acmFormatChooseA@4");
extern char msacm32_export_anchor_23 __asm__("_acmFormatChooseW@4");
extern char msacm32_export_anchor_24 __asm__("_acmFormatDetailsA@12");
extern char msacm32_export_anchor_25 __asm__("_acmFormatDetailsW@12");
extern char msacm32_export_anchor_26 __asm__("_acmFormatEnumA@20");
extern char msacm32_export_anchor_27 __asm__("_acmFormatEnumW@20");
extern char msacm32_export_anchor_28 __asm__("_acmFormatSuggest@20");
extern char msacm32_export_anchor_29 __asm__("_acmFormatTagDetailsA@12");
extern char msacm32_export_anchor_30 __asm__("_acmFormatTagDetailsW@12");
extern char msacm32_export_anchor_31 __asm__("_acmFormatTagEnumA@20");
extern char msacm32_export_anchor_32 __asm__("_acmFormatTagEnumW@20");
extern char msacm32_export_anchor_33 __asm__("_acmGetVersion@0");
extern char msacm32_export_anchor_34 __asm__("_acmMetrics@12");
extern char msacm32_export_anchor_35 __asm__("_acmStreamClose@8");
extern char msacm32_export_anchor_36 __asm__("_acmStreamConvert@12");
extern char msacm32_export_anchor_37 __asm__("_acmStreamMessage@16");
extern char msacm32_export_anchor_38 __asm__("_acmStreamOpen@32");
extern char msacm32_export_anchor_39 __asm__("_acmStreamPrepareHeader@12");
extern char msacm32_export_anchor_40 __asm__("_acmStreamReset@8");
extern char msacm32_export_anchor_41 __asm__("_acmStreamSize@16");
extern char msacm32_export_anchor_42 __asm__("_acmStreamUnprepareHeader@12");
__attribute__((used)) static const void *const msacm32_export_anchors[] = {
    &msacm32_export_anchor_0,
    &msacm32_export_anchor_1,
    &msacm32_export_anchor_2,
    &msacm32_export_anchor_3,
    &msacm32_export_anchor_4,
    &msacm32_export_anchor_5,
    &msacm32_export_anchor_6,
    &msacm32_export_anchor_7,
    &msacm32_export_anchor_8,
    &msacm32_export_anchor_9,
    &msacm32_export_anchor_10,
    &msacm32_export_anchor_11,
    &msacm32_export_anchor_12,
    &msacm32_export_anchor_13,
    &msacm32_export_anchor_14,
    &msacm32_export_anchor_15,
    &msacm32_export_anchor_16,
    &msacm32_export_anchor_17,
    &msacm32_export_anchor_18,
    &msacm32_export_anchor_19,
    &msacm32_export_anchor_20,
    &msacm32_export_anchor_21,
    &msacm32_export_anchor_22,
    &msacm32_export_anchor_23,
    &msacm32_export_anchor_24,
    &msacm32_export_anchor_25,
    &msacm32_export_anchor_26,
    &msacm32_export_anchor_27,
    &msacm32_export_anchor_28,
    &msacm32_export_anchor_29,
    &msacm32_export_anchor_30,
    &msacm32_export_anchor_31,
    &msacm32_export_anchor_32,
    &msacm32_export_anchor_33,
    &msacm32_export_anchor_34,
    &msacm32_export_anchor_35,
    &msacm32_export_anchor_36,
    &msacm32_export_anchor_37,
    &msacm32_export_anchor_38,
    &msacm32_export_anchor_39,
    &msacm32_export_anchor_40,
    &msacm32_export_anchor_41,
    &msacm32_export_anchor_42,
    0,
};
#elif defined(__x86_64__)
extern char msacm32_export_anchor_0 __asm__("PCM_DriverProc");
extern char msacm32_export_anchor_1 __asm__("acmDriverAddA");
extern char msacm32_export_anchor_2 __asm__("acmDriverAddW");
extern char msacm32_export_anchor_3 __asm__("acmDriverClose");
extern char msacm32_export_anchor_4 __asm__("acmDriverDetailsA");
extern char msacm32_export_anchor_5 __asm__("acmDriverDetailsW");
extern char msacm32_export_anchor_6 __asm__("acmDriverEnum");
extern char msacm32_export_anchor_7 __asm__("acmDriverID");
extern char msacm32_export_anchor_8 __asm__("acmDriverMessage");
extern char msacm32_export_anchor_9 __asm__("acmDriverOpen");
extern char msacm32_export_anchor_10 __asm__("acmDriverPriority");
extern char msacm32_export_anchor_11 __asm__("acmDriverRemove");
extern char msacm32_export_anchor_12 __asm__("acmFilterChooseA");
extern char msacm32_export_anchor_13 __asm__("acmFilterChooseW");
extern char msacm32_export_anchor_14 __asm__("acmFilterDetailsA");
extern char msacm32_export_anchor_15 __asm__("acmFilterDetailsW");
extern char msacm32_export_anchor_16 __asm__("acmFilterEnumA");
extern char msacm32_export_anchor_17 __asm__("acmFilterEnumW");
extern char msacm32_export_anchor_18 __asm__("acmFilterTagDetailsA");
extern char msacm32_export_anchor_19 __asm__("acmFilterTagDetailsW");
extern char msacm32_export_anchor_20 __asm__("acmFilterTagEnumA");
extern char msacm32_export_anchor_21 __asm__("acmFilterTagEnumW");
extern char msacm32_export_anchor_22 __asm__("acmFormatChooseA");
extern char msacm32_export_anchor_23 __asm__("acmFormatChooseW");
extern char msacm32_export_anchor_24 __asm__("acmFormatDetailsA");
extern char msacm32_export_anchor_25 __asm__("acmFormatDetailsW");
extern char msacm32_export_anchor_26 __asm__("acmFormatEnumA");
extern char msacm32_export_anchor_27 __asm__("acmFormatEnumW");
extern char msacm32_export_anchor_28 __asm__("acmFormatSuggest");
extern char msacm32_export_anchor_29 __asm__("acmFormatTagDetailsA");
extern char msacm32_export_anchor_30 __asm__("acmFormatTagDetailsW");
extern char msacm32_export_anchor_31 __asm__("acmFormatTagEnumA");
extern char msacm32_export_anchor_32 __asm__("acmFormatTagEnumW");
extern char msacm32_export_anchor_33 __asm__("acmGetVersion");
extern char msacm32_export_anchor_34 __asm__("acmMetrics");
extern char msacm32_export_anchor_35 __asm__("acmStreamClose");
extern char msacm32_export_anchor_36 __asm__("acmStreamConvert");
extern char msacm32_export_anchor_37 __asm__("acmStreamMessage");
extern char msacm32_export_anchor_38 __asm__("acmStreamOpen");
extern char msacm32_export_anchor_39 __asm__("acmStreamPrepareHeader");
extern char msacm32_export_anchor_40 __asm__("acmStreamReset");
extern char msacm32_export_anchor_41 __asm__("acmStreamSize");
extern char msacm32_export_anchor_42 __asm__("acmStreamUnprepareHeader");
__attribute__((used)) static const void *const msacm32_export_anchors[] = {
    &msacm32_export_anchor_0,
    &msacm32_export_anchor_1,
    &msacm32_export_anchor_2,
    &msacm32_export_anchor_3,
    &msacm32_export_anchor_4,
    &msacm32_export_anchor_5,
    &msacm32_export_anchor_6,
    &msacm32_export_anchor_7,
    &msacm32_export_anchor_8,
    &msacm32_export_anchor_9,
    &msacm32_export_anchor_10,
    &msacm32_export_anchor_11,
    &msacm32_export_anchor_12,
    &msacm32_export_anchor_13,
    &msacm32_export_anchor_14,
    &msacm32_export_anchor_15,
    &msacm32_export_anchor_16,
    &msacm32_export_anchor_17,
    &msacm32_export_anchor_18,
    &msacm32_export_anchor_19,
    &msacm32_export_anchor_20,
    &msacm32_export_anchor_21,
    &msacm32_export_anchor_22,
    &msacm32_export_anchor_23,
    &msacm32_export_anchor_24,
    &msacm32_export_anchor_25,
    &msacm32_export_anchor_26,
    &msacm32_export_anchor_27,
    &msacm32_export_anchor_28,
    &msacm32_export_anchor_29,
    &msacm32_export_anchor_30,
    &msacm32_export_anchor_31,
    &msacm32_export_anchor_32,
    &msacm32_export_anchor_33,
    &msacm32_export_anchor_34,
    &msacm32_export_anchor_35,
    &msacm32_export_anchor_36,
    &msacm32_export_anchor_37,
    &msacm32_export_anchor_38,
    &msacm32_export_anchor_39,
    &msacm32_export_anchor_40,
    &msacm32_export_anchor_41,
    &msacm32_export_anchor_42,
    0,
};
#elif defined(__aarch64__)
extern char msacm32_export_anchor_0 __asm__("PCM_DriverProc");
extern char msacm32_export_anchor_1 __asm__("acmDriverAddA");
extern char msacm32_export_anchor_2 __asm__("acmDriverAddW");
extern char msacm32_export_anchor_3 __asm__("acmDriverClose");
extern char msacm32_export_anchor_4 __asm__("acmDriverDetailsA");
extern char msacm32_export_anchor_5 __asm__("acmDriverDetailsW");
extern char msacm32_export_anchor_6 __asm__("acmDriverEnum");
extern char msacm32_export_anchor_7 __asm__("acmDriverID");
extern char msacm32_export_anchor_8 __asm__("acmDriverMessage");
extern char msacm32_export_anchor_9 __asm__("acmDriverOpen");
extern char msacm32_export_anchor_10 __asm__("acmDriverPriority");
extern char msacm32_export_anchor_11 __asm__("acmDriverRemove");
extern char msacm32_export_anchor_12 __asm__("acmFilterChooseA");
extern char msacm32_export_anchor_13 __asm__("acmFilterChooseW");
extern char msacm32_export_anchor_14 __asm__("acmFilterDetailsA");
extern char msacm32_export_anchor_15 __asm__("acmFilterDetailsW");
extern char msacm32_export_anchor_16 __asm__("acmFilterEnumA");
extern char msacm32_export_anchor_17 __asm__("acmFilterEnumW");
extern char msacm32_export_anchor_18 __asm__("acmFilterTagDetailsA");
extern char msacm32_export_anchor_19 __asm__("acmFilterTagDetailsW");
extern char msacm32_export_anchor_20 __asm__("acmFilterTagEnumA");
extern char msacm32_export_anchor_21 __asm__("acmFilterTagEnumW");
extern char msacm32_export_anchor_22 __asm__("acmFormatChooseA");
extern char msacm32_export_anchor_23 __asm__("acmFormatChooseW");
extern char msacm32_export_anchor_24 __asm__("acmFormatDetailsA");
extern char msacm32_export_anchor_25 __asm__("acmFormatDetailsW");
extern char msacm32_export_anchor_26 __asm__("acmFormatEnumA");
extern char msacm32_export_anchor_27 __asm__("acmFormatEnumW");
extern char msacm32_export_anchor_28 __asm__("acmFormatSuggest");
extern char msacm32_export_anchor_29 __asm__("acmFormatTagDetailsA");
extern char msacm32_export_anchor_30 __asm__("acmFormatTagDetailsW");
extern char msacm32_export_anchor_31 __asm__("acmFormatTagEnumA");
extern char msacm32_export_anchor_32 __asm__("acmFormatTagEnumW");
extern char msacm32_export_anchor_33 __asm__("acmGetVersion");
extern char msacm32_export_anchor_34 __asm__("acmMetrics");
extern char msacm32_export_anchor_35 __asm__("acmStreamClose");
extern char msacm32_export_anchor_36 __asm__("acmStreamConvert");
extern char msacm32_export_anchor_37 __asm__("acmStreamMessage");
extern char msacm32_export_anchor_38 __asm__("acmStreamOpen");
extern char msacm32_export_anchor_39 __asm__("acmStreamPrepareHeader");
extern char msacm32_export_anchor_40 __asm__("acmStreamReset");
extern char msacm32_export_anchor_41 __asm__("acmStreamSize");
extern char msacm32_export_anchor_42 __asm__("acmStreamUnprepareHeader");
__attribute__((used)) static const void *const msacm32_export_anchors[] = {
    &msacm32_export_anchor_0,
    &msacm32_export_anchor_1,
    &msacm32_export_anchor_2,
    &msacm32_export_anchor_3,
    &msacm32_export_anchor_4,
    &msacm32_export_anchor_5,
    &msacm32_export_anchor_6,
    &msacm32_export_anchor_7,
    &msacm32_export_anchor_8,
    &msacm32_export_anchor_9,
    &msacm32_export_anchor_10,
    &msacm32_export_anchor_11,
    &msacm32_export_anchor_12,
    &msacm32_export_anchor_13,
    &msacm32_export_anchor_14,
    &msacm32_export_anchor_15,
    &msacm32_export_anchor_16,
    &msacm32_export_anchor_17,
    &msacm32_export_anchor_18,
    &msacm32_export_anchor_19,
    &msacm32_export_anchor_20,
    &msacm32_export_anchor_21,
    &msacm32_export_anchor_22,
    &msacm32_export_anchor_23,
    &msacm32_export_anchor_24,
    &msacm32_export_anchor_25,
    &msacm32_export_anchor_26,
    &msacm32_export_anchor_27,
    &msacm32_export_anchor_28,
    &msacm32_export_anchor_29,
    &msacm32_export_anchor_30,
    &msacm32_export_anchor_31,
    &msacm32_export_anchor_32,
    &msacm32_export_anchor_33,
    &msacm32_export_anchor_34,
    &msacm32_export_anchor_35,
    &msacm32_export_anchor_36,
    &msacm32_export_anchor_37,
    &msacm32_export_anchor_38,
    &msacm32_export_anchor_39,
    &msacm32_export_anchor_40,
    &msacm32_export_anchor_41,
    &msacm32_export_anchor_42,
    0,
};
#endif
