/* windowscodecsext is Rust (sdk/lib/rust/windowscodecsext-rust); a CMake target needs one TU. */
typedef int windowscodecsext_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char windowscodecsext_export_anchor_0 __asm__("_DllGetClassObject@12");
extern char windowscodecsext_export_anchor_1 __asm__("_IWICColorTransform_Initialize_Proxy_W@20");
extern char windowscodecsext_export_anchor_2 __asm__("_WICCreateColorTransform_Proxy@4");
__attribute__((used)) static const void *const windowscodecsext_export_anchors[] = {
    &windowscodecsext_export_anchor_0,
    &windowscodecsext_export_anchor_1,
    &windowscodecsext_export_anchor_2,
    0,
};
#elif defined(__x86_64__)
extern char windowscodecsext_export_anchor_0 __asm__("DllGetClassObject");
extern char windowscodecsext_export_anchor_1 __asm__("IWICColorTransform_Initialize_Proxy_W");
extern char windowscodecsext_export_anchor_2 __asm__("WICCreateColorTransform_Proxy");
__attribute__((used)) static const void *const windowscodecsext_export_anchors[] = {
    &windowscodecsext_export_anchor_0,
    &windowscodecsext_export_anchor_1,
    &windowscodecsext_export_anchor_2,
    0,
};
#elif defined(__aarch64__)
extern char windowscodecsext_export_anchor_0 __asm__("DllGetClassObject");
extern char windowscodecsext_export_anchor_1 __asm__("IWICColorTransform_Initialize_Proxy_W");
extern char windowscodecsext_export_anchor_2 __asm__("WICCreateColorTransform_Proxy");
__attribute__((used)) static const void *const windowscodecsext_export_anchors[] = {
    &windowscodecsext_export_anchor_0,
    &windowscodecsext_export_anchor_1,
    &windowscodecsext_export_anchor_2,
    0,
};
#endif
