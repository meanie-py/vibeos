/* query is Rust (sdk/lib/rust/query-rust); a CMake target needs one TU. */
typedef int query_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char query_export_anchor_0 __asm__("_CIState@12");
extern char query_export_anchor_1 __asm__("_DllCanUnloadNow@0");
extern char query_export_anchor_2 __asm__("_DllGetClassObject@12");
extern char query_export_anchor_3 __asm__("_DllRegisterServer@0");
extern char query_export_anchor_4 __asm__("_DllUnregisterServer@0");
extern char query_export_anchor_5 __asm__("_LoadIFilter@12");
extern char query_export_anchor_6 __asm__("_LocateCatalogsA@24");
extern char query_export_anchor_7 __asm__("_LocateCatalogsW@24");
__attribute__((used)) static const void *const query_export_anchors[] = {
    &query_export_anchor_0,
    &query_export_anchor_1,
    &query_export_anchor_2,
    &query_export_anchor_3,
    &query_export_anchor_4,
    &query_export_anchor_5,
    &query_export_anchor_6,
    &query_export_anchor_7,
    0,
};
#elif defined(__x86_64__)
extern char query_export_anchor_0 __asm__("CIState");
extern char query_export_anchor_1 __asm__("DllCanUnloadNow");
extern char query_export_anchor_2 __asm__("DllGetClassObject");
extern char query_export_anchor_3 __asm__("DllRegisterServer");
extern char query_export_anchor_4 __asm__("DllUnregisterServer");
extern char query_export_anchor_5 __asm__("LoadIFilter");
extern char query_export_anchor_6 __asm__("LocateCatalogsA");
extern char query_export_anchor_7 __asm__("LocateCatalogsW");
__attribute__((used)) static const void *const query_export_anchors[] = {
    &query_export_anchor_0,
    &query_export_anchor_1,
    &query_export_anchor_2,
    &query_export_anchor_3,
    &query_export_anchor_4,
    &query_export_anchor_5,
    &query_export_anchor_6,
    &query_export_anchor_7,
    0,
};
#elif defined(__aarch64__)
extern char query_export_anchor_0 __asm__("CIState");
extern char query_export_anchor_1 __asm__("DllCanUnloadNow");
extern char query_export_anchor_2 __asm__("DllGetClassObject");
extern char query_export_anchor_3 __asm__("DllRegisterServer");
extern char query_export_anchor_4 __asm__("DllUnregisterServer");
extern char query_export_anchor_5 __asm__("LoadIFilter");
extern char query_export_anchor_6 __asm__("LocateCatalogsA");
extern char query_export_anchor_7 __asm__("LocateCatalogsW");
__attribute__((used)) static const void *const query_export_anchors[] = {
    &query_export_anchor_0,
    &query_export_anchor_1,
    &query_export_anchor_2,
    &query_export_anchor_3,
    &query_export_anchor_4,
    &query_export_anchor_5,
    &query_export_anchor_6,
    &query_export_anchor_7,
    0,
};
#endif
