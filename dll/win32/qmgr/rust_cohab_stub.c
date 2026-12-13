/* qmgr is Rust (sdk/lib/rust/qmgr-rust); a CMake target needs one TU. */
typedef int qmgr_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char qmgr_export_anchor_0 __asm__("_DllRegisterServer@0");
extern char qmgr_export_anchor_1 __asm__("_DllUnregisterServer@0");
extern char qmgr_export_anchor_2 __asm__("_ServiceMain@8");
__attribute__((used)) static const void *const qmgr_export_anchors[] = {
    &qmgr_export_anchor_0,
    &qmgr_export_anchor_1,
    &qmgr_export_anchor_2,
    0,
};
#elif defined(__x86_64__)
extern char qmgr_export_anchor_0 __asm__("DllRegisterServer");
extern char qmgr_export_anchor_1 __asm__("DllUnregisterServer");
extern char qmgr_export_anchor_2 __asm__("ServiceMain");
__attribute__((used)) static const void *const qmgr_export_anchors[] = {
    &qmgr_export_anchor_0,
    &qmgr_export_anchor_1,
    &qmgr_export_anchor_2,
    0,
};
#elif defined(__aarch64__)
extern char qmgr_export_anchor_0 __asm__("DllRegisterServer");
extern char qmgr_export_anchor_1 __asm__("DllUnregisterServer");
extern char qmgr_export_anchor_2 __asm__("ServiceMain");
__attribute__((used)) static const void *const qmgr_export_anchors[] = {
    &qmgr_export_anchor_0,
    &qmgr_export_anchor_1,
    &qmgr_export_anchor_2,
    0,
};
#endif
