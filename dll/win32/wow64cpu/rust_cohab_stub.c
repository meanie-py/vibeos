/* wow64cpu is Rust (sdk/lib/rust/wow64cpu-rust); a CMake target needs one TU. */
typedef int wow64cpu_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
__attribute__((used)) static const void *const wow64cpu_export_anchors[] = {
    0,
};
#elif defined(__x86_64__)
extern char wow64cpu_export_anchor_0 __asm__("BTCpuGetBopCode");
extern char wow64cpu_export_anchor_1 __asm__("BTCpuGetContext");
extern char wow64cpu_export_anchor_2 __asm__("BTCpuNotifyMapViewOfSection");
extern char wow64cpu_export_anchor_3 __asm__("BTCpuProcessInit");
extern char wow64cpu_export_anchor_4 __asm__("BTCpuResetToConsistentState");
extern char wow64cpu_export_anchor_5 __asm__("BTCpuSetContext");
extern char wow64cpu_export_anchor_6 __asm__("BTCpuSimulate");
extern char wow64cpu_export_anchor_7 __asm__("BTCpuThreadInit");
__attribute__((used)) static const void *const wow64cpu_export_anchors[] = {
    &wow64cpu_export_anchor_0,
    &wow64cpu_export_anchor_1,
    &wow64cpu_export_anchor_2,
    &wow64cpu_export_anchor_3,
    &wow64cpu_export_anchor_4,
    &wow64cpu_export_anchor_5,
    &wow64cpu_export_anchor_6,
    &wow64cpu_export_anchor_7,
    0,
};
#elif defined(__aarch64__)
__attribute__((used)) static const void *const wow64cpu_export_anchors[] = {
    0,
};
#endif
