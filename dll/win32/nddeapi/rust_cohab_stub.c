/* nddeapi is Rust (sdk/lib/rust/nddeapi-rust); a CMake target needs one TU. */
typedef int nddeapi_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char nddeapi_export_anchor_0 __asm__("_NDdeGetErrorStringA@12");
extern char nddeapi_export_anchor_1 __asm__("_NDdeGetErrorStringW@12");
extern char nddeapi_export_anchor_2 __asm__("_NDdeGetShareSecurityA@24");
extern char nddeapi_export_anchor_3 __asm__("_NDdeGetShareSecurityW@24");
extern char nddeapi_export_anchor_4 __asm__("_NDdeGetTrustedShareA@20");
extern char nddeapi_export_anchor_5 __asm__("_NDdeGetTrustedShareW@20");
extern char nddeapi_export_anchor_6 __asm__("_NDdeIsValidAppTopicListA@4");
extern char nddeapi_export_anchor_7 __asm__("_NDdeIsValidAppTopicListW@4");
extern char nddeapi_export_anchor_8 __asm__("_NDdeIsValidShareNameA@4");
extern char nddeapi_export_anchor_9 __asm__("_NDdeIsValidShareNameW@4");
extern char nddeapi_export_anchor_10 __asm__("_NDdeSetShareSecurityA@16");
extern char nddeapi_export_anchor_11 __asm__("_NDdeSetShareSecurityW@16");
extern char nddeapi_export_anchor_12 __asm__("_NDdeSetTrustedShareA@12");
extern char nddeapi_export_anchor_13 __asm__("_NDdeSetTrustedShareW@12");
extern char nddeapi_export_anchor_14 __asm__("_NDdeShareAddA@20");
extern char nddeapi_export_anchor_15 __asm__("_NDdeShareAddW@20");
extern char nddeapi_export_anchor_16 __asm__("_NDdeShareDelA@12");
extern char nddeapi_export_anchor_17 __asm__("_NDdeShareDelW@12");
extern char nddeapi_export_anchor_18 __asm__("_NDdeShareEnumA@24");
extern char nddeapi_export_anchor_19 __asm__("_NDdeShareEnumW@24");
extern char nddeapi_export_anchor_20 __asm__("_NDdeShareGetInfoA@28");
extern char nddeapi_export_anchor_21 __asm__("_NDdeShareGetInfoW@28");
extern char nddeapi_export_anchor_22 __asm__("_NDdeShareSetInfoA@24");
extern char nddeapi_export_anchor_23 __asm__("_NDdeShareSetInfoW@24");
extern char nddeapi_export_anchor_24 __asm__("_NDdeTrustedShareEnumA@24");
extern char nddeapi_export_anchor_25 __asm__("_NDdeTrustedShareEnumW@24");
__attribute__((used)) static const void *const nddeapi_export_anchors[] = {
    &nddeapi_export_anchor_0,
    &nddeapi_export_anchor_1,
    &nddeapi_export_anchor_2,
    &nddeapi_export_anchor_3,
    &nddeapi_export_anchor_4,
    &nddeapi_export_anchor_5,
    &nddeapi_export_anchor_6,
    &nddeapi_export_anchor_7,
    &nddeapi_export_anchor_8,
    &nddeapi_export_anchor_9,
    &nddeapi_export_anchor_10,
    &nddeapi_export_anchor_11,
    &nddeapi_export_anchor_12,
    &nddeapi_export_anchor_13,
    &nddeapi_export_anchor_14,
    &nddeapi_export_anchor_15,
    &nddeapi_export_anchor_16,
    &nddeapi_export_anchor_17,
    &nddeapi_export_anchor_18,
    &nddeapi_export_anchor_19,
    &nddeapi_export_anchor_20,
    &nddeapi_export_anchor_21,
    &nddeapi_export_anchor_22,
    &nddeapi_export_anchor_23,
    &nddeapi_export_anchor_24,
    &nddeapi_export_anchor_25,
    0,
};
#elif defined(__x86_64__)
extern char nddeapi_export_anchor_0 __asm__("NDdeGetErrorStringA");
extern char nddeapi_export_anchor_1 __asm__("NDdeGetErrorStringW");
extern char nddeapi_export_anchor_2 __asm__("NDdeGetShareSecurityA");
extern char nddeapi_export_anchor_3 __asm__("NDdeGetShareSecurityW");
extern char nddeapi_export_anchor_4 __asm__("NDdeGetTrustedShareA");
extern char nddeapi_export_anchor_5 __asm__("NDdeGetTrustedShareW");
extern char nddeapi_export_anchor_6 __asm__("NDdeIsValidAppTopicListA");
extern char nddeapi_export_anchor_7 __asm__("NDdeIsValidAppTopicListW");
extern char nddeapi_export_anchor_8 __asm__("NDdeIsValidShareNameA");
extern char nddeapi_export_anchor_9 __asm__("NDdeIsValidShareNameW");
extern char nddeapi_export_anchor_10 __asm__("NDdeSetShareSecurityA");
extern char nddeapi_export_anchor_11 __asm__("NDdeSetShareSecurityW");
extern char nddeapi_export_anchor_12 __asm__("NDdeSetTrustedShareA");
extern char nddeapi_export_anchor_13 __asm__("NDdeSetTrustedShareW");
extern char nddeapi_export_anchor_14 __asm__("NDdeShareAddA");
extern char nddeapi_export_anchor_15 __asm__("NDdeShareAddW");
extern char nddeapi_export_anchor_16 __asm__("NDdeShareDelA");
extern char nddeapi_export_anchor_17 __asm__("NDdeShareDelW");
extern char nddeapi_export_anchor_18 __asm__("NDdeShareEnumA");
extern char nddeapi_export_anchor_19 __asm__("NDdeShareEnumW");
extern char nddeapi_export_anchor_20 __asm__("NDdeShareGetInfoA");
extern char nddeapi_export_anchor_21 __asm__("NDdeShareGetInfoW");
extern char nddeapi_export_anchor_22 __asm__("NDdeShareSetInfoA");
extern char nddeapi_export_anchor_23 __asm__("NDdeShareSetInfoW");
extern char nddeapi_export_anchor_24 __asm__("NDdeTrustedShareEnumA");
extern char nddeapi_export_anchor_25 __asm__("NDdeTrustedShareEnumW");
__attribute__((used)) static const void *const nddeapi_export_anchors[] = {
    &nddeapi_export_anchor_0,
    &nddeapi_export_anchor_1,
    &nddeapi_export_anchor_2,
    &nddeapi_export_anchor_3,
    &nddeapi_export_anchor_4,
    &nddeapi_export_anchor_5,
    &nddeapi_export_anchor_6,
    &nddeapi_export_anchor_7,
    &nddeapi_export_anchor_8,
    &nddeapi_export_anchor_9,
    &nddeapi_export_anchor_10,
    &nddeapi_export_anchor_11,
    &nddeapi_export_anchor_12,
    &nddeapi_export_anchor_13,
    &nddeapi_export_anchor_14,
    &nddeapi_export_anchor_15,
    &nddeapi_export_anchor_16,
    &nddeapi_export_anchor_17,
    &nddeapi_export_anchor_18,
    &nddeapi_export_anchor_19,
    &nddeapi_export_anchor_20,
    &nddeapi_export_anchor_21,
    &nddeapi_export_anchor_22,
    &nddeapi_export_anchor_23,
    &nddeapi_export_anchor_24,
    &nddeapi_export_anchor_25,
    0,
};
#elif defined(__aarch64__)
extern char nddeapi_export_anchor_0 __asm__("NDdeGetErrorStringA");
extern char nddeapi_export_anchor_1 __asm__("NDdeGetErrorStringW");
extern char nddeapi_export_anchor_2 __asm__("NDdeGetShareSecurityA");
extern char nddeapi_export_anchor_3 __asm__("NDdeGetShareSecurityW");
extern char nddeapi_export_anchor_4 __asm__("NDdeGetTrustedShareA");
extern char nddeapi_export_anchor_5 __asm__("NDdeGetTrustedShareW");
extern char nddeapi_export_anchor_6 __asm__("NDdeIsValidAppTopicListA");
extern char nddeapi_export_anchor_7 __asm__("NDdeIsValidAppTopicListW");
extern char nddeapi_export_anchor_8 __asm__("NDdeIsValidShareNameA");
extern char nddeapi_export_anchor_9 __asm__("NDdeIsValidShareNameW");
extern char nddeapi_export_anchor_10 __asm__("NDdeSetShareSecurityA");
extern char nddeapi_export_anchor_11 __asm__("NDdeSetShareSecurityW");
extern char nddeapi_export_anchor_12 __asm__("NDdeSetTrustedShareA");
extern char nddeapi_export_anchor_13 __asm__("NDdeSetTrustedShareW");
extern char nddeapi_export_anchor_14 __asm__("NDdeShareAddA");
extern char nddeapi_export_anchor_15 __asm__("NDdeShareAddW");
extern char nddeapi_export_anchor_16 __asm__("NDdeShareDelA");
extern char nddeapi_export_anchor_17 __asm__("NDdeShareDelW");
extern char nddeapi_export_anchor_18 __asm__("NDdeShareEnumA");
extern char nddeapi_export_anchor_19 __asm__("NDdeShareEnumW");
extern char nddeapi_export_anchor_20 __asm__("NDdeShareGetInfoA");
extern char nddeapi_export_anchor_21 __asm__("NDdeShareGetInfoW");
extern char nddeapi_export_anchor_22 __asm__("NDdeShareSetInfoA");
extern char nddeapi_export_anchor_23 __asm__("NDdeShareSetInfoW");
extern char nddeapi_export_anchor_24 __asm__("NDdeTrustedShareEnumA");
extern char nddeapi_export_anchor_25 __asm__("NDdeTrustedShareEnumW");
__attribute__((used)) static const void *const nddeapi_export_anchors[] = {
    &nddeapi_export_anchor_0,
    &nddeapi_export_anchor_1,
    &nddeapi_export_anchor_2,
    &nddeapi_export_anchor_3,
    &nddeapi_export_anchor_4,
    &nddeapi_export_anchor_5,
    &nddeapi_export_anchor_6,
    &nddeapi_export_anchor_7,
    &nddeapi_export_anchor_8,
    &nddeapi_export_anchor_9,
    &nddeapi_export_anchor_10,
    &nddeapi_export_anchor_11,
    &nddeapi_export_anchor_12,
    &nddeapi_export_anchor_13,
    &nddeapi_export_anchor_14,
    &nddeapi_export_anchor_15,
    &nddeapi_export_anchor_16,
    &nddeapi_export_anchor_17,
    &nddeapi_export_anchor_18,
    &nddeapi_export_anchor_19,
    &nddeapi_export_anchor_20,
    &nddeapi_export_anchor_21,
    &nddeapi_export_anchor_22,
    &nddeapi_export_anchor_23,
    &nddeapi_export_anchor_24,
    &nddeapi_export_anchor_25,
    0,
};
#endif
