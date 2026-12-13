/* pstorec is Rust (sdk/lib/rust/pstorec-rust); a CMake target needs one TU. */
typedef int pstorec_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char pstorec_export_anchor_0 __asm__("_DllCanUnloadNow@0");
extern char pstorec_export_anchor_1 __asm__("_DllGetClassObject@12");
extern char pstorec_export_anchor_2 __asm__("_DllRegisterServer@0");
extern char pstorec_export_anchor_3 __asm__("_DllUnregisterServer@0");
extern char pstorec_export_anchor_4 __asm__("_PStoreCreateInstance@16");
__attribute__((used)) static const void *const pstorec_export_anchors[] = {
    &pstorec_export_anchor_0,
    &pstorec_export_anchor_1,
    &pstorec_export_anchor_2,
    &pstorec_export_anchor_3,
    &pstorec_export_anchor_4,
    0,
};
#elif defined(__x86_64__)
extern char pstorec_export_anchor_0 __asm__("DllCanUnloadNow");
extern char pstorec_export_anchor_1 __asm__("DllGetClassObject");
extern char pstorec_export_anchor_2 __asm__("DllRegisterServer");
extern char pstorec_export_anchor_3 __asm__("DllUnregisterServer");
extern char pstorec_export_anchor_4 __asm__("PStoreCreateInstance");
__attribute__((used)) static const void *const pstorec_export_anchors[] = {
    &pstorec_export_anchor_0,
    &pstorec_export_anchor_1,
    &pstorec_export_anchor_2,
    &pstorec_export_anchor_3,
    &pstorec_export_anchor_4,
    0,
};
#elif defined(__aarch64__)
extern char pstorec_export_anchor_0 __asm__("DllCanUnloadNow");
extern char pstorec_export_anchor_1 __asm__("DllGetClassObject");
extern char pstorec_export_anchor_2 __asm__("DllRegisterServer");
extern char pstorec_export_anchor_3 __asm__("DllUnregisterServer");
extern char pstorec_export_anchor_4 __asm__("PStoreCreateInstance");
__attribute__((used)) static const void *const pstorec_export_anchors[] = {
    &pstorec_export_anchor_0,
    &pstorec_export_anchor_1,
    &pstorec_export_anchor_2,
    &pstorec_export_anchor_3,
    &pstorec_export_anchor_4,
    0,
};
#endif
