/* quartz is Rust (sdk/lib/rust/quartz-rust); a CMake target needs one TU. */
typedef int quartz_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char quartz_export_anchor_0 __asm__("_AMGetErrorTextA@12");
extern char quartz_export_anchor_1 __asm__("_AMGetErrorTextW@12");
extern char quartz_export_anchor_2 __asm__("_AmpFactorToDB@4");
extern char quartz_export_anchor_3 __asm__("_DBToAmpFactor@4");
extern char quartz_export_anchor_4 __asm__("_DllCanUnloadNow@0");
extern char quartz_export_anchor_5 __asm__("_DllGetClassObject@12");
extern char quartz_export_anchor_6 __asm__("_DllRegisterServer@0");
extern char quartz_export_anchor_7 __asm__("_DllUnregisterServer@0");
extern char quartz_export_anchor_8 __asm__("_GetProxyDllInfo@8");
__attribute__((used)) static const void *const quartz_export_anchors[] = {
    &quartz_export_anchor_0,
    &quartz_export_anchor_1,
    &quartz_export_anchor_2,
    &quartz_export_anchor_3,
    &quartz_export_anchor_4,
    &quartz_export_anchor_5,
    &quartz_export_anchor_6,
    &quartz_export_anchor_7,
    &quartz_export_anchor_8,
    0,
};
#elif defined(__x86_64__)
extern char quartz_export_anchor_0 __asm__("AMGetErrorTextA");
extern char quartz_export_anchor_1 __asm__("AMGetErrorTextW");
extern char quartz_export_anchor_2 __asm__("AmpFactorToDB");
extern char quartz_export_anchor_3 __asm__("DBToAmpFactor");
extern char quartz_export_anchor_4 __asm__("DllCanUnloadNow");
extern char quartz_export_anchor_5 __asm__("DllGetClassObject");
extern char quartz_export_anchor_6 __asm__("DllRegisterServer");
extern char quartz_export_anchor_7 __asm__("DllUnregisterServer");
extern char quartz_export_anchor_8 __asm__("GetProxyDllInfo");
__attribute__((used)) static const void *const quartz_export_anchors[] = {
    &quartz_export_anchor_0,
    &quartz_export_anchor_1,
    &quartz_export_anchor_2,
    &quartz_export_anchor_3,
    &quartz_export_anchor_4,
    &quartz_export_anchor_5,
    &quartz_export_anchor_6,
    &quartz_export_anchor_7,
    &quartz_export_anchor_8,
    0,
};
#elif defined(__aarch64__)
extern char quartz_export_anchor_0 __asm__("AMGetErrorTextA");
extern char quartz_export_anchor_1 __asm__("AMGetErrorTextW");
extern char quartz_export_anchor_2 __asm__("AmpFactorToDB");
extern char quartz_export_anchor_3 __asm__("DBToAmpFactor");
extern char quartz_export_anchor_4 __asm__("DllCanUnloadNow");
extern char quartz_export_anchor_5 __asm__("DllGetClassObject");
extern char quartz_export_anchor_6 __asm__("DllRegisterServer");
extern char quartz_export_anchor_7 __asm__("DllUnregisterServer");
extern char quartz_export_anchor_8 __asm__("GetProxyDllInfo");
__attribute__((used)) static const void *const quartz_export_anchors[] = {
    &quartz_export_anchor_0,
    &quartz_export_anchor_1,
    &quartz_export_anchor_2,
    &quartz_export_anchor_3,
    &quartz_export_anchor_4,
    &quartz_export_anchor_5,
    &quartz_export_anchor_6,
    &quartz_export_anchor_7,
    &quartz_export_anchor_8,
    0,
};
#endif
