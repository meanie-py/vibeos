/* modemui is Rust (sdk/lib/rust/modemui-rust); a CMake target needs one TU. */
typedef int modemui_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char modemui_export_anchor_0 __asm__("_ModemCplDlgProc@16");
extern char modemui_export_anchor_1 __asm__("_ModemPropPagesProvider@16");
__attribute__((used)) static const void *const modemui_export_anchors[] = {
    &modemui_export_anchor_0,
    &modemui_export_anchor_1,
    0,
};
#elif defined(__x86_64__)
extern char modemui_export_anchor_0 __asm__("ModemCplDlgProc");
extern char modemui_export_anchor_1 __asm__("ModemPropPagesProvider");
__attribute__((used)) static const void *const modemui_export_anchors[] = {
    &modemui_export_anchor_0,
    &modemui_export_anchor_1,
    0,
};
#elif defined(__aarch64__)
extern char modemui_export_anchor_0 __asm__("ModemCplDlgProc");
extern char modemui_export_anchor_1 __asm__("ModemPropPagesProvider");
__attribute__((used)) static const void *const modemui_export_anchors[] = {
    &modemui_export_anchor_0,
    &modemui_export_anchor_1,
    0,
};
#endif
