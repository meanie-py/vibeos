/* dpnet is Rust (sdk/lib/rust/dpnet-rust); a CMake target needs one TU. */
typedef int dpnet_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char dpnet_export_anchor_0 __asm__("_DirectPlay8Create@12");
extern char dpnet_export_anchor_1 __asm__("_DllCanUnloadNow@0");
extern char dpnet_export_anchor_2 __asm__("_DllGetClassObject@12");
extern char dpnet_export_anchor_3 __asm__("_DllRegisterServer@0");
extern char dpnet_export_anchor_4 __asm__("_DllUnregisterServer@0");
__attribute__((used)) static const void *const dpnet_export_anchors[] = {
    &dpnet_export_anchor_0,
    &dpnet_export_anchor_1,
    &dpnet_export_anchor_2,
    &dpnet_export_anchor_3,
    &dpnet_export_anchor_4,
    0,
};
#elif defined(__x86_64__)
extern char dpnet_export_anchor_0 __asm__("DirectPlay8Create");
extern char dpnet_export_anchor_1 __asm__("DllCanUnloadNow");
extern char dpnet_export_anchor_2 __asm__("DllGetClassObject");
extern char dpnet_export_anchor_3 __asm__("DllRegisterServer");
extern char dpnet_export_anchor_4 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const dpnet_export_anchors[] = {
    &dpnet_export_anchor_0,
    &dpnet_export_anchor_1,
    &dpnet_export_anchor_2,
    &dpnet_export_anchor_3,
    &dpnet_export_anchor_4,
    0,
};
#elif defined(__aarch64__)
extern char dpnet_export_anchor_0 __asm__("DirectPlay8Create");
extern char dpnet_export_anchor_1 __asm__("DllCanUnloadNow");
extern char dpnet_export_anchor_2 __asm__("DllGetClassObject");
extern char dpnet_export_anchor_3 __asm__("DllRegisterServer");
extern char dpnet_export_anchor_4 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const dpnet_export_anchors[] = {
    &dpnet_export_anchor_0,
    &dpnet_export_anchor_1,
    &dpnet_export_anchor_2,
    &dpnet_export_anchor_3,
    &dpnet_export_anchor_4,
    0,
};
#endif
