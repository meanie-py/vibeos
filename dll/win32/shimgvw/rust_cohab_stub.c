/* shimgvw is Rust (sdk/lib/rust/shimgvw-rust); a CMake target needs one TU. */
typedef int shimgvw_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char shimgvw_export_anchor_0 __asm__("_DllCanUnloadNow@0");
extern char shimgvw_export_anchor_1 __asm__("_DllGetClassObject@12");
extern char shimgvw_export_anchor_2 __asm__("_DllRegisterServer@0");
extern char shimgvw_export_anchor_3 __asm__("_DllUnregisterServer@0");
extern char shimgvw_export_anchor_4 __asm__("_ImageView_Fullscreen@16");
extern char shimgvw_export_anchor_5 __asm__("_ImageView_FullscreenA@16");
extern char shimgvw_export_anchor_6 __asm__("_ImageView_FullscreenW@16");
extern char shimgvw_export_anchor_7 __asm__("_ImageView_PrintTo@16");
extern char shimgvw_export_anchor_8 __asm__("_ImageView_PrintToA@16");
extern char shimgvw_export_anchor_9 __asm__("_ImageView_PrintToW@16");
__attribute__((used)) static const void *const shimgvw_export_anchors[] = {
    &shimgvw_export_anchor_0,
    &shimgvw_export_anchor_1,
    &shimgvw_export_anchor_2,
    &shimgvw_export_anchor_3,
    &shimgvw_export_anchor_4,
    &shimgvw_export_anchor_5,
    &shimgvw_export_anchor_6,
    &shimgvw_export_anchor_7,
    &shimgvw_export_anchor_8,
    &shimgvw_export_anchor_9,
    0,
};
#elif defined(__x86_64__)
extern char shimgvw_export_anchor_0 __asm__("DllCanUnloadNow");
extern char shimgvw_export_anchor_1 __asm__("DllGetClassObject");
extern char shimgvw_export_anchor_2 __asm__("DllRegisterServer");
extern char shimgvw_export_anchor_3 __asm__("DllUnregisterServer");
extern char shimgvw_export_anchor_4 __asm__("ImageView_Fullscreen");
extern char shimgvw_export_anchor_5 __asm__("ImageView_FullscreenA");
extern char shimgvw_export_anchor_6 __asm__("ImageView_FullscreenW");
extern char shimgvw_export_anchor_7 __asm__("ImageView_PrintTo");
extern char shimgvw_export_anchor_8 __asm__("ImageView_PrintToA");
extern char shimgvw_export_anchor_9 __asm__("ImageView_PrintToW");
__attribute__((used)) static const void *const shimgvw_export_anchors[] = {
    &shimgvw_export_anchor_0,
    &shimgvw_export_anchor_1,
    &shimgvw_export_anchor_2,
    &shimgvw_export_anchor_3,
    &shimgvw_export_anchor_4,
    &shimgvw_export_anchor_5,
    &shimgvw_export_anchor_6,
    &shimgvw_export_anchor_7,
    &shimgvw_export_anchor_8,
    &shimgvw_export_anchor_9,
    0,
};
#elif defined(__aarch64__)
extern char shimgvw_export_anchor_0 __asm__("DllCanUnloadNow");
extern char shimgvw_export_anchor_1 __asm__("DllGetClassObject");
extern char shimgvw_export_anchor_2 __asm__("DllRegisterServer");
extern char shimgvw_export_anchor_3 __asm__("DllUnregisterServer");
extern char shimgvw_export_anchor_4 __asm__("ImageView_Fullscreen");
extern char shimgvw_export_anchor_5 __asm__("ImageView_FullscreenA");
extern char shimgvw_export_anchor_6 __asm__("ImageView_FullscreenW");
extern char shimgvw_export_anchor_7 __asm__("ImageView_PrintTo");
extern char shimgvw_export_anchor_8 __asm__("ImageView_PrintToA");
extern char shimgvw_export_anchor_9 __asm__("ImageView_PrintToW");
__attribute__((used)) static const void *const shimgvw_export_anchors[] = {
    &shimgvw_export_anchor_0,
    &shimgvw_export_anchor_1,
    &shimgvw_export_anchor_2,
    &shimgvw_export_anchor_3,
    &shimgvw_export_anchor_4,
    &shimgvw_export_anchor_5,
    &shimgvw_export_anchor_6,
    &shimgvw_export_anchor_7,
    &shimgvw_export_anchor_8,
    &shimgvw_export_anchor_9,
    0,
};
#endif
