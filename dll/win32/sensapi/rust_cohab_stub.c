/* sensapi is Rust (sdk/lib/rust/sensapi-rust); a CMake target needs one TU. */
typedef int sensapi_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char sensapi_export_anchor_0 __asm__("_IsDestinationReachableA@8");
extern char sensapi_export_anchor_1 __asm__("_IsDestinationReachableW@8");
extern char sensapi_export_anchor_2 __asm__("_IsNetworkAlive@4");
__attribute__((used)) static const void *const sensapi_export_anchors[] = {
    &sensapi_export_anchor_0,
    &sensapi_export_anchor_1,
    &sensapi_export_anchor_2,
    0,
};
#elif defined(__x86_64__)
extern char sensapi_export_anchor_0 __asm__("IsDestinationReachableA");
extern char sensapi_export_anchor_1 __asm__("IsDestinationReachableW");
extern char sensapi_export_anchor_2 __asm__("IsNetworkAlive");
__attribute__((used)) static const void *const sensapi_export_anchors[] = {
    &sensapi_export_anchor_0,
    &sensapi_export_anchor_1,
    &sensapi_export_anchor_2,
    0,
};
#elif defined(__aarch64__)
extern char sensapi_export_anchor_0 __asm__("IsDestinationReachableA");
extern char sensapi_export_anchor_1 __asm__("IsDestinationReachableW");
extern char sensapi_export_anchor_2 __asm__("IsNetworkAlive");
__attribute__((used)) static const void *const sensapi_export_anchors[] = {
    &sensapi_export_anchor_0,
    &sensapi_export_anchor_1,
    &sensapi_export_anchor_2,
    0,
};
#endif
