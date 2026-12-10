/* dpwsockx is Rust (sdk/lib/rust/dpwsockx-rust); a CMake target needs one TU. */
typedef int dpwsockx_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char dpwsockx_export_anchor_0 __asm__("_SPInit@4");
__attribute__((used)) static const void *const dpwsockx_export_anchors[] = {
    &dpwsockx_export_anchor_0,
    0,
};
#elif defined(__x86_64__)
extern char dpwsockx_export_anchor_0 __asm__("SPInit");
__attribute__((used)) static const void *const dpwsockx_export_anchors[] = {
    &dpwsockx_export_anchor_0,
    0,
};
#elif defined(__aarch64__)
extern char dpwsockx_export_anchor_0 __asm__("SPInit");
__attribute__((used)) static const void *const dpwsockx_export_anchors[] = {
    &dpwsockx_export_anchor_0,
    0,
};
#endif
