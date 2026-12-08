/* ntprint is Rust (sdk/lib/rust/ntprint-rust); a CMake target needs one TU. */
typedef int ntprint_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char ntprint_export_anchor_0 __asm__("_PSetupCreateMonitorInfo@8");
extern char ntprint_export_anchor_1 __asm__("_PSetupDestroyMonitorInfo@4");
extern char ntprint_export_anchor_2 __asm__("_PSetupEnumMonitor@16");
__attribute__((used)) static const void *const ntprint_export_anchors[] = {
    &ntprint_export_anchor_0,
    &ntprint_export_anchor_1,
    &ntprint_export_anchor_2,
    0,
};
#elif defined(__x86_64__)
extern char ntprint_export_anchor_0 __asm__("PSetupCreateMonitorInfo");
extern char ntprint_export_anchor_1 __asm__("PSetupDestroyMonitorInfo");
extern char ntprint_export_anchor_2 __asm__("PSetupEnumMonitor");
__attribute__((used)) static const void *const ntprint_export_anchors[] = {
    &ntprint_export_anchor_0,
    &ntprint_export_anchor_1,
    &ntprint_export_anchor_2,
    0,
};
#elif defined(__aarch64__)
extern char ntprint_export_anchor_0 __asm__("PSetupCreateMonitorInfo");
extern char ntprint_export_anchor_1 __asm__("PSetupDestroyMonitorInfo");
extern char ntprint_export_anchor_2 __asm__("PSetupEnumMonitor");
__attribute__((used)) static const void *const ntprint_export_anchors[] = {
    &ntprint_export_anchor_0,
    &ntprint_export_anchor_1,
    &ntprint_export_anchor_2,
    0,
};
#endif
