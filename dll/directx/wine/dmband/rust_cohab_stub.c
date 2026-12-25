/* dmband is Rust (sdk/lib/rust/dmband-rust); a CMake target needs one TU. */
typedef int dmband_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char dmband_export_anchor_0 __asm__("_DllCanUnloadNow@0");
extern char dmband_export_anchor_1 __asm__("_DllGetClassObject@12");
extern char dmband_export_anchor_2 __asm__("_DllRegisterServer@0");
extern char dmband_export_anchor_3 __asm__("_DllUnregisterServer@0");
__attribute__((used)) static const void *const dmband_export_anchors[] = {
    &dmband_export_anchor_0,
    &dmband_export_anchor_1,
    &dmband_export_anchor_2,
    &dmband_export_anchor_3,
    0,
};
#elif defined(__x86_64__)
extern char dmband_export_anchor_0 __asm__("DllCanUnloadNow");
extern char dmband_export_anchor_1 __asm__("DllGetClassObject");
extern char dmband_export_anchor_2 __asm__("DllRegisterServer");
extern char dmband_export_anchor_3 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const dmband_export_anchors[] = {
    &dmband_export_anchor_0,
    &dmband_export_anchor_1,
    &dmband_export_anchor_2,
    &dmband_export_anchor_3,
    0,
};
#elif defined(__aarch64__)
extern char dmband_export_anchor_0 __asm__("DllCanUnloadNow");
extern char dmband_export_anchor_1 __asm__("DllGetClassObject");
extern char dmband_export_anchor_2 __asm__("DllRegisterServer");
extern char dmband_export_anchor_3 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const dmband_export_anchors[] = {
    &dmband_export_anchor_0,
    &dmband_export_anchor_1,
    &dmband_export_anchor_2,
    &dmband_export_anchor_3,
    0,
};
#endif
