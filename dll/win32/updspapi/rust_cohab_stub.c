/* updspapi is Rust (sdk/lib/rust/updspapi-rust); a CMake target needs one TU. */
typedef int updspapi_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char updspapi_export_anchor_0 __asm__("_UpdSpSetDynamicStringA@12");
__attribute__((used)) static const void *const updspapi_export_anchors[] = {
    &updspapi_export_anchor_0,
    0,
};
#elif defined(__x86_64__)
extern char updspapi_export_anchor_0 __asm__("UpdSpSetDynamicStringA");
__attribute__((used)) static const void *const updspapi_export_anchors[] = {
    &updspapi_export_anchor_0,
    0,
};
#elif defined(__aarch64__)
extern char updspapi_export_anchor_0 __asm__("UpdSpSetDynamicStringA");
__attribute__((used)) static const void *const updspapi_export_anchors[] = {
    &updspapi_export_anchor_0,
    0,
};
#endif
