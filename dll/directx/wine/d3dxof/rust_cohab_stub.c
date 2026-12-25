/* d3dxof is Rust (sdk/lib/rust/d3dxof-rust); a CMake target needs one TU. */
typedef int d3dxof_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char d3dxof_export_anchor_0 __asm__("_DirectXFileCreate@4");
extern char d3dxof_export_anchor_1 __asm__("_DllCanUnloadNow@0");
extern char d3dxof_export_anchor_2 __asm__("_DllGetClassObject@12");
extern char d3dxof_export_anchor_3 __asm__("_DllRegisterServer@0");
extern char d3dxof_export_anchor_4 __asm__("_DllUnregisterServer@0");
__attribute__((used)) static const void *const d3dxof_export_anchors[] = {
    &d3dxof_export_anchor_0,
    &d3dxof_export_anchor_1,
    &d3dxof_export_anchor_2,
    &d3dxof_export_anchor_3,
    &d3dxof_export_anchor_4,
    0,
};
#elif defined(__x86_64__)
extern char d3dxof_export_anchor_0 __asm__("DirectXFileCreate");
extern char d3dxof_export_anchor_1 __asm__("DllCanUnloadNow");
extern char d3dxof_export_anchor_2 __asm__("DllGetClassObject");
extern char d3dxof_export_anchor_3 __asm__("DllRegisterServer");
extern char d3dxof_export_anchor_4 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const d3dxof_export_anchors[] = {
    &d3dxof_export_anchor_0,
    &d3dxof_export_anchor_1,
    &d3dxof_export_anchor_2,
    &d3dxof_export_anchor_3,
    &d3dxof_export_anchor_4,
    0,
};
#elif defined(__aarch64__)
extern char d3dxof_export_anchor_0 __asm__("DirectXFileCreate");
extern char d3dxof_export_anchor_1 __asm__("DllCanUnloadNow");
extern char d3dxof_export_anchor_2 __asm__("DllGetClassObject");
extern char d3dxof_export_anchor_3 __asm__("DllRegisterServer");
extern char d3dxof_export_anchor_4 __asm__("DllUnregisterServer");
__attribute__((used)) static const void *const d3dxof_export_anchors[] = {
    &d3dxof_export_anchor_0,
    &d3dxof_export_anchor_1,
    &d3dxof_export_anchor_2,
    &d3dxof_export_anchor_3,
    &d3dxof_export_anchor_4,
    0,
};
#endif
