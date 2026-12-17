/* msgsm32 is Rust (sdk/lib/rust/msgsm32-rust); a CMake target needs one TU. */
typedef int msgsm32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char msgsm32_export_anchor_0 __asm__("_GSM_DriverProc@20");
__attribute__((used)) static const void *const msgsm32_export_anchors[] = {
    &msgsm32_export_anchor_0,
    0,
};
#elif defined(__x86_64__)
extern char msgsm32_export_anchor_0 __asm__("GSM_DriverProc");
__attribute__((used)) static const void *const msgsm32_export_anchors[] = {
    &msgsm32_export_anchor_0,
    0,
};
#elif defined(__aarch64__)
extern char msgsm32_export_anchor_0 __asm__("GSM_DriverProc");
__attribute__((used)) static const void *const msgsm32_export_anchors[] = {
    &msgsm32_export_anchor_0,
    0,
};
#endif
