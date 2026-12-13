/* ieframe is Rust (sdk/lib/rust/ieframe-rust); a CMake target needs one TU. */
typedef int ieframe_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char ieframe_export_anchor_0 __asm__("_DllCanUnloadNow@0");
extern char ieframe_export_anchor_1 __asm__("_DllGetClassObject@12");
extern char ieframe_export_anchor_2 __asm__("_DllRegisterServer@0");
extern char ieframe_export_anchor_3 __asm__("_DllUnregisterServer@0");
extern char ieframe_export_anchor_4 __asm__("_IEGetWriteableHKCU@4");
extern char ieframe_export_anchor_5 __asm__("_IERefreshElevationPolicy@0");
extern char ieframe_export_anchor_6 __asm__("_IEWinMain@8");
extern char ieframe_export_anchor_7 __asm__("_OpenURL@16");
extern char ieframe_export_anchor_8 __asm__("_SetQueryNetSessionCount@4");
__attribute__((used)) static const void *const ieframe_export_anchors[] = {
    &ieframe_export_anchor_0,
    &ieframe_export_anchor_1,
    &ieframe_export_anchor_2,
    &ieframe_export_anchor_3,
    &ieframe_export_anchor_4,
    &ieframe_export_anchor_5,
    &ieframe_export_anchor_6,
    &ieframe_export_anchor_7,
    &ieframe_export_anchor_8,
    0,
};
#elif defined(__x86_64__)
extern char ieframe_export_anchor_0 __asm__("DllCanUnloadNow");
extern char ieframe_export_anchor_1 __asm__("DllGetClassObject");
extern char ieframe_export_anchor_2 __asm__("DllRegisterServer");
extern char ieframe_export_anchor_3 __asm__("DllUnregisterServer");
extern char ieframe_export_anchor_4 __asm__("IEGetWriteableHKCU");
extern char ieframe_export_anchor_5 __asm__("IERefreshElevationPolicy");
extern char ieframe_export_anchor_6 __asm__("IEWinMain");
extern char ieframe_export_anchor_7 __asm__("OpenURL");
extern char ieframe_export_anchor_8 __asm__("SetQueryNetSessionCount");
__attribute__((used)) static const void *const ieframe_export_anchors[] = {
    &ieframe_export_anchor_0,
    &ieframe_export_anchor_1,
    &ieframe_export_anchor_2,
    &ieframe_export_anchor_3,
    &ieframe_export_anchor_4,
    &ieframe_export_anchor_5,
    &ieframe_export_anchor_6,
    &ieframe_export_anchor_7,
    &ieframe_export_anchor_8,
    0,
};
#elif defined(__aarch64__)
extern char ieframe_export_anchor_0 __asm__("DllCanUnloadNow");
extern char ieframe_export_anchor_1 __asm__("DllGetClassObject");
extern char ieframe_export_anchor_2 __asm__("DllRegisterServer");
extern char ieframe_export_anchor_3 __asm__("DllUnregisterServer");
extern char ieframe_export_anchor_4 __asm__("IEGetWriteableHKCU");
extern char ieframe_export_anchor_5 __asm__("IERefreshElevationPolicy");
extern char ieframe_export_anchor_6 __asm__("IEWinMain");
extern char ieframe_export_anchor_7 __asm__("OpenURL");
extern char ieframe_export_anchor_8 __asm__("SetQueryNetSessionCount");
__attribute__((used)) static const void *const ieframe_export_anchors[] = {
    &ieframe_export_anchor_0,
    &ieframe_export_anchor_1,
    &ieframe_export_anchor_2,
    &ieframe_export_anchor_3,
    &ieframe_export_anchor_4,
    &ieframe_export_anchor_5,
    &ieframe_export_anchor_6,
    &ieframe_export_anchor_7,
    &ieframe_export_anchor_8,
    0,
};
#endif
