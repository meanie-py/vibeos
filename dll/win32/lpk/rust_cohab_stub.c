/* lpk is Rust (sdk/lib/rust/lpk-rust); a CMake target needs one TU. */
typedef int lpk_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char lpk_export_anchor_0 __asm__("_LpkDrawTextEx@40");
extern char lpk_export_anchor_1 __asm__("_LpkExtTextOut@36");
extern char lpk_export_anchor_2 __asm__("_LpkGetCharacterPlacement@28");
extern char lpk_export_anchor_3 __asm__("_LpkGetTextExtentExPoint@36");
extern char lpk_export_anchor_4 __asm__("_LpkInitialize@4");
extern char lpk_export_anchor_5 __asm__("_LpkPSMTextOut@24");
extern char lpk_export_anchor_6 __asm__("_LpkTabbedTextOut@48");
extern char lpk_export_anchor_7 __asm__("_LpkUseGDIWidthCache@20");
extern char lpk_export_anchor_8 __asm__("_ftsWordBreak@20");
__attribute__((used)) static const void *const lpk_export_anchors[] = {
    &lpk_export_anchor_0,
    &lpk_export_anchor_1,
    &lpk_export_anchor_2,
    &lpk_export_anchor_3,
    &lpk_export_anchor_4,
    &lpk_export_anchor_5,
    &lpk_export_anchor_6,
    &lpk_export_anchor_7,
    &lpk_export_anchor_8,
    0,
};
#elif defined(__x86_64__)
extern char lpk_export_anchor_0 __asm__("LpkDrawTextEx");
extern char lpk_export_anchor_1 __asm__("LpkExtTextOut");
extern char lpk_export_anchor_2 __asm__("LpkGetCharacterPlacement");
extern char lpk_export_anchor_3 __asm__("LpkGetTextExtentExPoint");
extern char lpk_export_anchor_4 __asm__("LpkInitialize");
extern char lpk_export_anchor_5 __asm__("LpkPSMTextOut");
extern char lpk_export_anchor_6 __asm__("LpkTabbedTextOut");
extern char lpk_export_anchor_7 __asm__("LpkUseGDIWidthCache");
extern char lpk_export_anchor_8 __asm__("ftsWordBreak");
__attribute__((used)) static const void *const lpk_export_anchors[] = {
    &lpk_export_anchor_0,
    &lpk_export_anchor_1,
    &lpk_export_anchor_2,
    &lpk_export_anchor_3,
    &lpk_export_anchor_4,
    &lpk_export_anchor_5,
    &lpk_export_anchor_6,
    &lpk_export_anchor_7,
    &lpk_export_anchor_8,
    0,
};
#elif defined(__aarch64__)
extern char lpk_export_anchor_0 __asm__("LpkDrawTextEx");
extern char lpk_export_anchor_1 __asm__("LpkExtTextOut");
extern char lpk_export_anchor_2 __asm__("LpkGetCharacterPlacement");
extern char lpk_export_anchor_3 __asm__("LpkGetTextExtentExPoint");
extern char lpk_export_anchor_4 __asm__("LpkInitialize");
extern char lpk_export_anchor_5 __asm__("LpkPSMTextOut");
extern char lpk_export_anchor_6 __asm__("LpkTabbedTextOut");
extern char lpk_export_anchor_7 __asm__("LpkUseGDIWidthCache");
extern char lpk_export_anchor_8 __asm__("ftsWordBreak");
__attribute__((used)) static const void *const lpk_export_anchors[] = {
    &lpk_export_anchor_0,
    &lpk_export_anchor_1,
    &lpk_export_anchor_2,
    &lpk_export_anchor_3,
    &lpk_export_anchor_4,
    &lpk_export_anchor_5,
    &lpk_export_anchor_6,
    &lpk_export_anchor_7,
    &lpk_export_anchor_8,
    0,
};
#endif
