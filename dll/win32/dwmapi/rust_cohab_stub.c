/* dwmapi is Rust (sdk/lib/rust/dwmapi-rust); a CMake target needs one TU. */
typedef int dwmapi_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char dwmapi_export_anchor_0 __asm__("_DwmAttachMilContent@4");
extern char dwmapi_export_anchor_1 __asm__("_DwmDefWindowProc@20");
extern char dwmapi_export_anchor_2 __asm__("_DwmDetachMilContent@4");
extern char dwmapi_export_anchor_3 __asm__("_DwmEnableBlurBehindWindow@8");
extern char dwmapi_export_anchor_4 __asm__("_DwmEnableComposition@4");
extern char dwmapi_export_anchor_5 __asm__("_DwmEnableMMCSS@4");
extern char dwmapi_export_anchor_6 __asm__("_DwmExtendFrameIntoClientArea@8");
extern char dwmapi_export_anchor_7 __asm__("_DwmFlush@0");
extern char dwmapi_export_anchor_8 __asm__("_DwmGetColorizationColor@8");
extern char dwmapi_export_anchor_9 __asm__("_DwmGetCompositionTimingInfo@8");
extern char dwmapi_export_anchor_10 __asm__("_DwmGetGraphicsStreamClient@8");
extern char dwmapi_export_anchor_11 __asm__("_DwmGetGraphicsStreamTransformHint@8");
extern char dwmapi_export_anchor_12 __asm__("_DwmGetTransportAttributes@12");
extern char dwmapi_export_anchor_13 __asm__("_DwmGetWindowAttribute@16");
extern char dwmapi_export_anchor_14 __asm__("_DwmInvalidateIconicBitmaps@4");
extern char dwmapi_export_anchor_15 __asm__("_DwmIsCompositionEnabled@4");
extern char dwmapi_export_anchor_16 __asm__("_DwmRegisterThumbnail@12");
extern char dwmapi_export_anchor_17 __asm__("_DwmSetIconicLivePreviewBitmap@16");
extern char dwmapi_export_anchor_18 __asm__("_DwmSetIconicThumbnail@12");
extern char dwmapi_export_anchor_19 __asm__("_DwmSetPresentParameters@8");
extern char dwmapi_export_anchor_20 __asm__("_DwmSetWindowAttribute@16");
extern char dwmapi_export_anchor_21 __asm__("_DwmUnregisterThumbnail@4");
extern char dwmapi_export_anchor_22 __asm__("_DwmUpdateThumbnailProperties@8");
extern char dwmapi_export_anchor_23 __asm__("_DwmpGetColorizationParameters@4");
__attribute__((used)) static const void *const dwmapi_export_anchors[] = {
    &dwmapi_export_anchor_0,
    &dwmapi_export_anchor_1,
    &dwmapi_export_anchor_2,
    &dwmapi_export_anchor_3,
    &dwmapi_export_anchor_4,
    &dwmapi_export_anchor_5,
    &dwmapi_export_anchor_6,
    &dwmapi_export_anchor_7,
    &dwmapi_export_anchor_8,
    &dwmapi_export_anchor_9,
    &dwmapi_export_anchor_10,
    &dwmapi_export_anchor_11,
    &dwmapi_export_anchor_12,
    &dwmapi_export_anchor_13,
    &dwmapi_export_anchor_14,
    &dwmapi_export_anchor_15,
    &dwmapi_export_anchor_16,
    &dwmapi_export_anchor_17,
    &dwmapi_export_anchor_18,
    &dwmapi_export_anchor_19,
    &dwmapi_export_anchor_20,
    &dwmapi_export_anchor_21,
    &dwmapi_export_anchor_22,
    &dwmapi_export_anchor_23,
    0,
};
#elif defined(__x86_64__)
extern char dwmapi_export_anchor_0 __asm__("DwmAttachMilContent");
extern char dwmapi_export_anchor_1 __asm__("DwmDefWindowProc");
extern char dwmapi_export_anchor_2 __asm__("DwmDetachMilContent");
extern char dwmapi_export_anchor_3 __asm__("DwmEnableBlurBehindWindow");
extern char dwmapi_export_anchor_4 __asm__("DwmEnableComposition");
extern char dwmapi_export_anchor_5 __asm__("DwmEnableMMCSS");
extern char dwmapi_export_anchor_6 __asm__("DwmExtendFrameIntoClientArea");
extern char dwmapi_export_anchor_7 __asm__("DwmFlush");
extern char dwmapi_export_anchor_8 __asm__("DwmGetColorizationColor");
extern char dwmapi_export_anchor_9 __asm__("DwmGetCompositionTimingInfo");
extern char dwmapi_export_anchor_10 __asm__("DwmGetGraphicsStreamClient");
extern char dwmapi_export_anchor_11 __asm__("DwmGetGraphicsStreamTransformHint");
extern char dwmapi_export_anchor_12 __asm__("DwmGetTransportAttributes");
extern char dwmapi_export_anchor_13 __asm__("DwmGetWindowAttribute");
extern char dwmapi_export_anchor_14 __asm__("DwmInvalidateIconicBitmaps");
extern char dwmapi_export_anchor_15 __asm__("DwmIsCompositionEnabled");
extern char dwmapi_export_anchor_16 __asm__("DwmRegisterThumbnail");
extern char dwmapi_export_anchor_17 __asm__("DwmSetIconicLivePreviewBitmap");
extern char dwmapi_export_anchor_18 __asm__("DwmSetIconicThumbnail");
extern char dwmapi_export_anchor_19 __asm__("DwmSetPresentParameters");
extern char dwmapi_export_anchor_20 __asm__("DwmSetWindowAttribute");
extern char dwmapi_export_anchor_21 __asm__("DwmUnregisterThumbnail");
extern char dwmapi_export_anchor_22 __asm__("DwmUpdateThumbnailProperties");
extern char dwmapi_export_anchor_23 __asm__("DwmpGetColorizationParameters");
__attribute__((used)) static const void *const dwmapi_export_anchors[] = {
    &dwmapi_export_anchor_0,
    &dwmapi_export_anchor_1,
    &dwmapi_export_anchor_2,
    &dwmapi_export_anchor_3,
    &dwmapi_export_anchor_4,
    &dwmapi_export_anchor_5,
    &dwmapi_export_anchor_6,
    &dwmapi_export_anchor_7,
    &dwmapi_export_anchor_8,
    &dwmapi_export_anchor_9,
    &dwmapi_export_anchor_10,
    &dwmapi_export_anchor_11,
    &dwmapi_export_anchor_12,
    &dwmapi_export_anchor_13,
    &dwmapi_export_anchor_14,
    &dwmapi_export_anchor_15,
    &dwmapi_export_anchor_16,
    &dwmapi_export_anchor_17,
    &dwmapi_export_anchor_18,
    &dwmapi_export_anchor_19,
    &dwmapi_export_anchor_20,
    &dwmapi_export_anchor_21,
    &dwmapi_export_anchor_22,
    &dwmapi_export_anchor_23,
    0,
};
#elif defined(__aarch64__)
extern char dwmapi_export_anchor_0 __asm__("DwmAttachMilContent");
extern char dwmapi_export_anchor_1 __asm__("DwmDefWindowProc");
extern char dwmapi_export_anchor_2 __asm__("DwmDetachMilContent");
extern char dwmapi_export_anchor_3 __asm__("DwmEnableBlurBehindWindow");
extern char dwmapi_export_anchor_4 __asm__("DwmEnableComposition");
extern char dwmapi_export_anchor_5 __asm__("DwmEnableMMCSS");
extern char dwmapi_export_anchor_6 __asm__("DwmExtendFrameIntoClientArea");
extern char dwmapi_export_anchor_7 __asm__("DwmFlush");
extern char dwmapi_export_anchor_8 __asm__("DwmGetColorizationColor");
extern char dwmapi_export_anchor_9 __asm__("DwmGetCompositionTimingInfo");
extern char dwmapi_export_anchor_10 __asm__("DwmGetGraphicsStreamClient");
extern char dwmapi_export_anchor_11 __asm__("DwmGetGraphicsStreamTransformHint");
extern char dwmapi_export_anchor_12 __asm__("DwmGetTransportAttributes");
extern char dwmapi_export_anchor_13 __asm__("DwmGetWindowAttribute");
extern char dwmapi_export_anchor_14 __asm__("DwmInvalidateIconicBitmaps");
extern char dwmapi_export_anchor_15 __asm__("DwmIsCompositionEnabled");
extern char dwmapi_export_anchor_16 __asm__("DwmRegisterThumbnail");
extern char dwmapi_export_anchor_17 __asm__("DwmSetIconicLivePreviewBitmap");
extern char dwmapi_export_anchor_18 __asm__("DwmSetIconicThumbnail");
extern char dwmapi_export_anchor_19 __asm__("DwmSetPresentParameters");
extern char dwmapi_export_anchor_20 __asm__("DwmSetWindowAttribute");
extern char dwmapi_export_anchor_21 __asm__("DwmUnregisterThumbnail");
extern char dwmapi_export_anchor_22 __asm__("DwmUpdateThumbnailProperties");
extern char dwmapi_export_anchor_23 __asm__("DwmpGetColorizationParameters");
__attribute__((used)) static const void *const dwmapi_export_anchors[] = {
    &dwmapi_export_anchor_0,
    &dwmapi_export_anchor_1,
    &dwmapi_export_anchor_2,
    &dwmapi_export_anchor_3,
    &dwmapi_export_anchor_4,
    &dwmapi_export_anchor_5,
    &dwmapi_export_anchor_6,
    &dwmapi_export_anchor_7,
    &dwmapi_export_anchor_8,
    &dwmapi_export_anchor_9,
    &dwmapi_export_anchor_10,
    &dwmapi_export_anchor_11,
    &dwmapi_export_anchor_12,
    &dwmapi_export_anchor_13,
    &dwmapi_export_anchor_14,
    &dwmapi_export_anchor_15,
    &dwmapi_export_anchor_16,
    &dwmapi_export_anchor_17,
    &dwmapi_export_anchor_18,
    &dwmapi_export_anchor_19,
    &dwmapi_export_anchor_20,
    &dwmapi_export_anchor_21,
    &dwmapi_export_anchor_22,
    &dwmapi_export_anchor_23,
    0,
};
#endif
