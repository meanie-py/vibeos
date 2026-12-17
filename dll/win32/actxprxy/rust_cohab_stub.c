/* actxprxy is Rust (sdk/lib/rust/actxprxy-rust); a CMake target needs one TU. */
typedef int actxprxy_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char actxprxy_export_anchor_0 __asm__("_DllCanUnloadNow@0");
extern char actxprxy_export_anchor_1 __asm__("_DllGetClassObject@12");
extern char actxprxy_export_anchor_2 __asm__("_DllRegisterServer@0");
extern char actxprxy_export_anchor_3 __asm__("_DllUnregisterServer@0");
extern char actxprxy_export_anchor_4 __asm__("_GetProxyDllInfo@8");
__attribute__((used)) static const void *const actxprxy_export_anchors[] = {
    &actxprxy_export_anchor_0,
    &actxprxy_export_anchor_1,
    &actxprxy_export_anchor_2,
    &actxprxy_export_anchor_3,
    &actxprxy_export_anchor_4,
    0,
};
#elif defined(__x86_64__)
extern char actxprxy_export_anchor_0 __asm__("DllCanUnloadNow");
extern char actxprxy_export_anchor_1 __asm__("DllGetClassObject");
extern char actxprxy_export_anchor_2 __asm__("DllRegisterServer");
extern char actxprxy_export_anchor_3 __asm__("DllUnregisterServer");
extern char actxprxy_export_anchor_4 __asm__("GetProxyDllInfo");
__attribute__((used)) static const void *const actxprxy_export_anchors[] = {
    &actxprxy_export_anchor_0,
    &actxprxy_export_anchor_1,
    &actxprxy_export_anchor_2,
    &actxprxy_export_anchor_3,
    &actxprxy_export_anchor_4,
    0,
};
#elif defined(__aarch64__)
extern char actxprxy_export_anchor_0 __asm__("DllCanUnloadNow");
extern char actxprxy_export_anchor_1 __asm__("DllGetClassObject");
extern char actxprxy_export_anchor_2 __asm__("DllRegisterServer");
extern char actxprxy_export_anchor_3 __asm__("DllUnregisterServer");
extern char actxprxy_export_anchor_4 __asm__("GetProxyDllInfo");
__attribute__((used)) static const void *const actxprxy_export_anchors[] = {
    &actxprxy_export_anchor_0,
    &actxprxy_export_anchor_1,
    &actxprxy_export_anchor_2,
    &actxprxy_export_anchor_3,
    &actxprxy_export_anchor_4,
    0,
};
#endif
