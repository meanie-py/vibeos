/* scrrun is Rust (sdk/lib/rust/scrrun-rust); a CMake target needs one TU. */
typedef int scrrun_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char scrrun_export_anchor_0 __asm__("_DllCanUnloadNow@0");
extern char scrrun_export_anchor_1 __asm__("_DllGetClassObject@12");
extern char scrrun_export_anchor_2 __asm__("_DllRegisterServer@0");
extern char scrrun_export_anchor_3 __asm__("_DllUnregisterServer@0");
extern char scrrun_export_anchor_4 __asm__("_DoOpenPipeStream@12");
__attribute__((used)) static const void *const scrrun_export_anchors[] = {
    &scrrun_export_anchor_0,
    &scrrun_export_anchor_1,
    &scrrun_export_anchor_2,
    &scrrun_export_anchor_3,
    &scrrun_export_anchor_4,
    0,
};
#elif defined(__x86_64__)
extern char scrrun_export_anchor_0 __asm__("DllCanUnloadNow");
extern char scrrun_export_anchor_1 __asm__("DllGetClassObject");
extern char scrrun_export_anchor_2 __asm__("DllRegisterServer");
extern char scrrun_export_anchor_3 __asm__("DllUnregisterServer");
extern char scrrun_export_anchor_4 __asm__("DoOpenPipeStream");
__attribute__((used)) static const void *const scrrun_export_anchors[] = {
    &scrrun_export_anchor_0,
    &scrrun_export_anchor_1,
    &scrrun_export_anchor_2,
    &scrrun_export_anchor_3,
    &scrrun_export_anchor_4,
    0,
};
#elif defined(__aarch64__)
extern char scrrun_export_anchor_0 __asm__("DllCanUnloadNow");
extern char scrrun_export_anchor_1 __asm__("DllGetClassObject");
extern char scrrun_export_anchor_2 __asm__("DllRegisterServer");
extern char scrrun_export_anchor_3 __asm__("DllUnregisterServer");
extern char scrrun_export_anchor_4 __asm__("DoOpenPipeStream");
__attribute__((used)) static const void *const scrrun_export_anchors[] = {
    &scrrun_export_anchor_0,
    &scrrun_export_anchor_1,
    &scrrun_export_anchor_2,
    &scrrun_export_anchor_3,
    &scrrun_export_anchor_4,
    0,
};
#endif
