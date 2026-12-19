/* msxml4 is Rust (sdk/lib/rust/msxml4-rust); a CMake target needs one TU. */
typedef int msxml4_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char msxml4_export_anchor_0 __asm__("_DllCanUnloadNow@0");
extern char msxml4_export_anchor_1 __asm__("_DllRegisterServer@0");
extern char msxml4_export_anchor_2 __asm__("_DllUnregisterServer@0");
__attribute__((used)) static const void *const msxml4_export_anchors[] = {
    &msxml4_export_anchor_0,
    &msxml4_export_anchor_1,
    &msxml4_export_anchor_2,
    0,
};
#elif defined(__x86_64__)
extern char msxml4_export_anchor_0 __asm__("DllCanUnloadNow");
extern char msxml4_export_anchor_1 __asm__("DllRegisterServer");
extern char msxml4_export_anchor_2 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const msxml4_export_anchors[] = {
    &msxml4_export_anchor_0,
    &msxml4_export_anchor_1,
    &msxml4_export_anchor_2,
    0,
};
#elif defined(__aarch64__)
extern char msxml4_export_anchor_0 __asm__("DllCanUnloadNow");
extern char msxml4_export_anchor_1 __asm__("DllRegisterServer");
extern char msxml4_export_anchor_2 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const msxml4_export_anchors[] = {
    &msxml4_export_anchor_0,
    &msxml4_export_anchor_1,
    &msxml4_export_anchor_2,
    0,
};
#endif
