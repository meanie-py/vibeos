/* dciman32 is Rust (sdk/lib/rust/dciman32-rust); a CMake target needs one TU. */
typedef int dciman32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char dciman32_export_anchor_0 __asm__("_DCICloseProvider@4");
extern char dciman32_export_anchor_1 __asm__("_DCICreatePrimary@8");
extern char dciman32_export_anchor_2 __asm__("_DCIOpenProvider@0");
extern char dciman32_export_anchor_3 __asm__("_DllMain@12");
__attribute__((used)) static const void *const dciman32_export_anchors[] = {
    &dciman32_export_anchor_0,
    &dciman32_export_anchor_1,
    &dciman32_export_anchor_2,
    &dciman32_export_anchor_3,
    0,
};
#elif defined(__x86_64__)
extern char dciman32_export_anchor_0 __asm__("DCICloseProvider");
extern char dciman32_export_anchor_1 __asm__("DCICreatePrimary");
extern char dciman32_export_anchor_2 __asm__("DCIOpenProvider");
extern char dciman32_export_anchor_3 __asm__("DllMain");
__attribute__((used)) static const void *const dciman32_export_anchors[] = {
    &dciman32_export_anchor_0,
    &dciman32_export_anchor_1,
    &dciman32_export_anchor_2,
    &dciman32_export_anchor_3,
    0,
};
#elif defined(__aarch64__)
extern char dciman32_export_anchor_0 __asm__("DCICloseProvider");
extern char dciman32_export_anchor_1 __asm__("DCICreatePrimary");
extern char dciman32_export_anchor_2 __asm__("DCIOpenProvider");
extern char dciman32_export_anchor_3 __asm__("DllMain");
__attribute__((used)) static const void *const dciman32_export_anchors[] = {
    &dciman32_export_anchor_0,
    &dciman32_export_anchor_1,
    &dciman32_export_anchor_2,
    &dciman32_export_anchor_3,
    0,
};
#endif
