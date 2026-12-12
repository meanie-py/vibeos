/* hhctrl is Rust (sdk/lib/rust/hhctrl-rust); a CMake target needs one TU. */
typedef int hhctrl_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char hhctrl_export_anchor_0 __asm__("_DllGetClassObject@12");
extern char hhctrl_export_anchor_1 __asm__("_DllRegisterServer@0");
extern char hhctrl_export_anchor_2 __asm__("_DllUnregisterServer@0");
extern char hhctrl_export_anchor_3 __asm__("_HtmlHelpA@16");
extern char hhctrl_export_anchor_4 __asm__("_HtmlHelpW@16");
extern char hhctrl_export_anchor_5 __asm__("_doWinMain@8");
__attribute__((used)) static const void *const hhctrl_export_anchors[] = {
    &hhctrl_export_anchor_0,
    &hhctrl_export_anchor_1,
    &hhctrl_export_anchor_2,
    &hhctrl_export_anchor_3,
    &hhctrl_export_anchor_4,
    &hhctrl_export_anchor_5,
    0,
};
#elif defined(__x86_64__)
extern char hhctrl_export_anchor_0 __asm__("DllGetClassObject");
extern char hhctrl_export_anchor_1 __asm__("DllRegisterServer");
extern char hhctrl_export_anchor_2 __asm__("DllUnregisterServer");
extern char hhctrl_export_anchor_3 __asm__("HtmlHelpA");
extern char hhctrl_export_anchor_4 __asm__("HtmlHelpW");
extern char hhctrl_export_anchor_5 __asm__("doWinMain");
__attribute__((used)) static const void *const hhctrl_export_anchors[] = {
    &hhctrl_export_anchor_0,
    &hhctrl_export_anchor_1,
    &hhctrl_export_anchor_2,
    &hhctrl_export_anchor_3,
    &hhctrl_export_anchor_4,
    &hhctrl_export_anchor_5,
    0,
};
#elif defined(__aarch64__)
extern char hhctrl_export_anchor_0 __asm__("DllGetClassObject");
extern char hhctrl_export_anchor_1 __asm__("DllRegisterServer");
extern char hhctrl_export_anchor_2 __asm__("DllUnregisterServer");
extern char hhctrl_export_anchor_3 __asm__("HtmlHelpA");
extern char hhctrl_export_anchor_4 __asm__("HtmlHelpW");
extern char hhctrl_export_anchor_5 __asm__("doWinMain");
__attribute__((used)) static const void *const hhctrl_export_anchors[] = {
    &hhctrl_export_anchor_0,
    &hhctrl_export_anchor_1,
    &hhctrl_export_anchor_2,
    &hhctrl_export_anchor_3,
    &hhctrl_export_anchor_4,
    &hhctrl_export_anchor_5,
    0,
};
#endif
