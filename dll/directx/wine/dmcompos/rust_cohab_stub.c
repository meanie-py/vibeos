/* dmcompos is Rust (sdk/lib/rust/dmcompos-rust); a CMake target needs one TU. */
typedef int dmcompos_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char dmcompos_export_anchor_0 __asm__("_DllCanUnloadNow@0");
extern char dmcompos_export_anchor_1 __asm__("_DllGetClassObject@12");
extern char dmcompos_export_anchor_2 __asm__("_DllRegisterServer@0");
extern char dmcompos_export_anchor_3 __asm__("_DllUnregisterServer@0");
__attribute__((used)) static const void *const dmcompos_export_anchors[] = {
    &dmcompos_export_anchor_0,
    &dmcompos_export_anchor_1,
    &dmcompos_export_anchor_2,
    &dmcompos_export_anchor_3,
    0,
};
#elif defined(__x86_64__)
extern char dmcompos_export_anchor_0 __asm__("DllCanUnloadNow");
extern char dmcompos_export_anchor_1 __asm__("DllGetClassObject");
extern char dmcompos_export_anchor_2 __asm__("DllRegisterServer");
extern char dmcompos_export_anchor_3 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const dmcompos_export_anchors[] = {
    &dmcompos_export_anchor_0,
    &dmcompos_export_anchor_1,
    &dmcompos_export_anchor_2,
    &dmcompos_export_anchor_3,
    0,
};
#elif defined(__aarch64__)
extern char dmcompos_export_anchor_0 __asm__("DllCanUnloadNow");
extern char dmcompos_export_anchor_1 __asm__("DllGetClassObject");
extern char dmcompos_export_anchor_2 __asm__("DllRegisterServer");
extern char dmcompos_export_anchor_3 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const dmcompos_export_anchors[] = {
    &dmcompos_export_anchor_0,
    &dmcompos_export_anchor_1,
    &dmcompos_export_anchor_2,
    &dmcompos_export_anchor_3,
    0,
};
#endif
