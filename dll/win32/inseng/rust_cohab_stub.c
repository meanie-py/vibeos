/* inseng is Rust (sdk/lib/rust/inseng-rust); a CMake target needs one TU. */
typedef int inseng_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char inseng_export_anchor_0 __asm__("_CheckTrustEx@20");
extern char inseng_export_anchor_1 __asm__("_DllCanUnloadNow@0");
extern char inseng_export_anchor_2 __asm__("_DllGetClassObject@12");
extern char inseng_export_anchor_3 __asm__("_DllInstall@8");
extern char inseng_export_anchor_4 __asm__("_DllRegisterServer@0");
extern char inseng_export_anchor_5 __asm__("_DllUnregisterServer@0");
extern char inseng_export_anchor_6 __asm__("_GetICifFileFromFile@8");
extern char inseng_export_anchor_7 __asm__("_GetICifRWFileFromFile@8");
__attribute__((used)) static const void *const inseng_export_anchors[] = {
    &inseng_export_anchor_0,
    &inseng_export_anchor_1,
    &inseng_export_anchor_2,
    &inseng_export_anchor_3,
    &inseng_export_anchor_4,
    &inseng_export_anchor_5,
    &inseng_export_anchor_6,
    &inseng_export_anchor_7,
    0,
};
#elif defined(__x86_64__)
extern char inseng_export_anchor_0 __asm__("CheckTrustEx");
extern char inseng_export_anchor_1 __asm__("DllCanUnloadNow");
extern char inseng_export_anchor_2 __asm__("DllGetClassObject");
extern char inseng_export_anchor_3 __asm__("DllInstall");
extern char inseng_export_anchor_4 __asm__("DllRegisterServer");
extern char inseng_export_anchor_5 __asm__("DllUnregisterServer");
extern char inseng_export_anchor_6 __asm__("GetICifFileFromFile");
extern char inseng_export_anchor_7 __asm__("GetICifRWFileFromFile");
__attribute__((used)) static const void *const inseng_export_anchors[] = {
    &inseng_export_anchor_0,
    &inseng_export_anchor_1,
    &inseng_export_anchor_2,
    &inseng_export_anchor_3,
    &inseng_export_anchor_4,
    &inseng_export_anchor_5,
    &inseng_export_anchor_6,
    &inseng_export_anchor_7,
    0,
};
#elif defined(__aarch64__)
extern char inseng_export_anchor_0 __asm__("CheckTrustEx");
extern char inseng_export_anchor_1 __asm__("DllCanUnloadNow");
extern char inseng_export_anchor_2 __asm__("DllGetClassObject");
extern char inseng_export_anchor_3 __asm__("DllInstall");
extern char inseng_export_anchor_4 __asm__("DllRegisterServer");
extern char inseng_export_anchor_5 __asm__("DllUnregisterServer");
extern char inseng_export_anchor_6 __asm__("GetICifFileFromFile");
extern char inseng_export_anchor_7 __asm__("GetICifRWFileFromFile");
__attribute__((used)) static const void *const inseng_export_anchors[] = {
    &inseng_export_anchor_0,
    &inseng_export_anchor_1,
    &inseng_export_anchor_2,
    &inseng_export_anchor_3,
    &inseng_export_anchor_4,
    &inseng_export_anchor_5,
    &inseng_export_anchor_6,
    &inseng_export_anchor_7,
    0,
};
#endif
