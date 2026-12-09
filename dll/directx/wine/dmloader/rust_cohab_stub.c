/* dmloader is Rust (sdk/lib/rust/dmloader-rust); a CMake target needs one TU. */
typedef int dmloader_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char dmloader_export_anchor_0 __asm__("_DllCanUnloadNow@0");
extern char dmloader_export_anchor_1 __asm__("_DllGetClassObject@12");
extern char dmloader_export_anchor_2 __asm__("_DllRegisterServer@0");
extern char dmloader_export_anchor_3 __asm__("_DllUnregisterServer@0");
__attribute__((used)) static const void *const dmloader_export_anchors[] = {
    &dmloader_export_anchor_0,
    &dmloader_export_anchor_1,
    &dmloader_export_anchor_2,
    &dmloader_export_anchor_3,
    0,
};
#elif defined(__x86_64__)
extern char dmloader_export_anchor_0 __asm__("DllCanUnloadNow");
extern char dmloader_export_anchor_1 __asm__("DllGetClassObject");
extern char dmloader_export_anchor_2 __asm__("DllRegisterServer");
extern char dmloader_export_anchor_3 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const dmloader_export_anchors[] = {
    &dmloader_export_anchor_0,
    &dmloader_export_anchor_1,
    &dmloader_export_anchor_2,
    &dmloader_export_anchor_3,
    0,
};
#elif defined(__aarch64__)
extern char dmloader_export_anchor_0 __asm__("DllCanUnloadNow");
extern char dmloader_export_anchor_1 __asm__("DllGetClassObject");
extern char dmloader_export_anchor_2 __asm__("DllRegisterServer");
extern char dmloader_export_anchor_3 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const dmloader_export_anchors[] = {
    &dmloader_export_anchor_0,
    &dmloader_export_anchor_1,
    &dmloader_export_anchor_2,
    &dmloader_export_anchor_3,
    0,
};
#endif
