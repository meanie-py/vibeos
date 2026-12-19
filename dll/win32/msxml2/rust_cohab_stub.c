/* msxml2 is Rust (sdk/lib/rust/msxml2-rust); a CMake target needs one TU. */
typedef int msxml2_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char msxml2_export_anchor_0 __asm__("_DllCanUnloadNow@0");
extern char msxml2_export_anchor_1 __asm__("_DllRegisterServer@0");
extern char msxml2_export_anchor_2 __asm__("_DllUnregisterServer@0");
__attribute__((used)) static const void *const msxml2_export_anchors[] = {
    &msxml2_export_anchor_0,
    &msxml2_export_anchor_1,
    &msxml2_export_anchor_2,
    0,
};
#elif defined(__x86_64__)
extern char msxml2_export_anchor_0 __asm__("DllCanUnloadNow");
extern char msxml2_export_anchor_1 __asm__("DllRegisterServer");
extern char msxml2_export_anchor_2 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const msxml2_export_anchors[] = {
    &msxml2_export_anchor_0,
    &msxml2_export_anchor_1,
    &msxml2_export_anchor_2,
    0,
};
#elif defined(__aarch64__)
extern char msxml2_export_anchor_0 __asm__("DllCanUnloadNow");
extern char msxml2_export_anchor_1 __asm__("DllRegisterServer");
extern char msxml2_export_anchor_2 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const msxml2_export_anchors[] = {
    &msxml2_export_anchor_0,
    &msxml2_export_anchor_1,
    &msxml2_export_anchor_2,
    0,
};
#endif
