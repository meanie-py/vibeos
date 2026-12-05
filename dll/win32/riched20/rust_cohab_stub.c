/* riched20 is Rust (sdk/lib/rust/riched20-rust); a CMake target needs one TU. */
typedef int riched20_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char riched20_export_anchor_0 __asm__("_CreateTextServices@12");
extern char riched20_export_anchor_1 __asm__("_REExtendedRegisterClass@0");
extern char riched20_export_anchor_2 __asm__("_RichEdit10ANSIWndProc@16");
extern char riched20_export_anchor_3 __asm__("_RichEditANSIWndProc@16");
__attribute__((used)) static const void *const riched20_export_anchors[] = {
    &riched20_export_anchor_0,
    &riched20_export_anchor_1,
    &riched20_export_anchor_2,
    &riched20_export_anchor_3,
    0,
};
#elif defined(__x86_64__)
extern char riched20_export_anchor_0 __asm__("CreateTextServices");
extern char riched20_export_anchor_1 __asm__("REExtendedRegisterClass");
extern char riched20_export_anchor_2 __asm__("RichEdit10ANSIWndProc");
extern char riched20_export_anchor_3 __asm__("RichEditANSIWndProc");
__attribute__((used)) static const void *const riched20_export_anchors[] = {
    &riched20_export_anchor_0,
    &riched20_export_anchor_1,
    &riched20_export_anchor_2,
    &riched20_export_anchor_3,
    0,
};
#elif defined(__aarch64__)
extern char riched20_export_anchor_0 __asm__("CreateTextServices");
extern char riched20_export_anchor_1 __asm__("REExtendedRegisterClass");
extern char riched20_export_anchor_2 __asm__("RichEdit10ANSIWndProc");
extern char riched20_export_anchor_3 __asm__("RichEditANSIWndProc");
__attribute__((used)) static const void *const riched20_export_anchors[] = {
    &riched20_export_anchor_0,
    &riched20_export_anchor_1,
    &riched20_export_anchor_2,
    &riched20_export_anchor_3,
    0,
};
#endif
