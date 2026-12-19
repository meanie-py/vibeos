/* traffic is Rust (sdk/lib/rust/traffic-rust); a CMake target needs one TU. */
typedef int traffic_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char traffic_export_anchor_0 __asm__("_TcDeregisterClient@4");
extern char traffic_export_anchor_1 __asm__("_TcRegisterClient@16");
__attribute__((used)) static const void *const traffic_export_anchors[] = {
    &traffic_export_anchor_0,
    &traffic_export_anchor_1,
    0,
};
#elif defined(__x86_64__)
extern char traffic_export_anchor_0 __asm__("TcDeregisterClient");
extern char traffic_export_anchor_1 __asm__("TcRegisterClient");
__attribute__((used)) static const void *const traffic_export_anchors[] = {
    &traffic_export_anchor_0,
    &traffic_export_anchor_1,
    0,
};
#elif defined(__aarch64__)
extern char traffic_export_anchor_0 __asm__("TcDeregisterClient");
extern char traffic_export_anchor_1 __asm__("TcRegisterClient");
__attribute__((used)) static const void *const traffic_export_anchors[] = {
    &traffic_export_anchor_0,
    &traffic_export_anchor_1,
    0,
};
#endif
