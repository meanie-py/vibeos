/* printui is Rust (sdk/lib/rust/printui-rust); a CMake target needs one TU. */
typedef int printui_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char printui_export_anchor_0 __asm__("_PrintUIEntryW@16");
__attribute__((used)) static const void *const printui_export_anchors[] = {
    &printui_export_anchor_0,
    0,
};
#elif defined(__x86_64__)
extern char printui_export_anchor_0 __asm__("PrintUIEntryW");
__attribute__((used)) static const void *const printui_export_anchors[] = {
    &printui_export_anchor_0,
    0,
};
#elif defined(__aarch64__)
extern char printui_export_anchor_0 __asm__("PrintUIEntryW");
__attribute__((used)) static const void *const printui_export_anchors[] = {
    &printui_export_anchor_0,
    0,
};
#endif
