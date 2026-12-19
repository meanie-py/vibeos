/* fontsub is Rust (sdk/lib/rust/fontsub-rust); a CMake target needs one TU. */
typedef int fontsub_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char fontsub_export_anchor_0 __asm__("_CreateFontPackage");
__attribute__((used)) static const void *const fontsub_export_anchors[] = {
    &fontsub_export_anchor_0,
    0,
};
#elif defined(__x86_64__)
extern char fontsub_export_anchor_0 __asm__("CreateFontPackage");
__attribute__((used)) static const void *const fontsub_export_anchors[] = {
    &fontsub_export_anchor_0,
    0,
};
#elif defined(__aarch64__)
extern char fontsub_export_anchor_0 __asm__("CreateFontPackage");
__attribute__((used)) static const void *const fontsub_export_anchors[] = {
    &fontsub_export_anchor_0,
    0,
};
#endif
