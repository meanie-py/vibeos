/* msacm32drv is Rust (sdk/lib/rust/msacm32drv-rust); a CMake target needs one TU. */
typedef int msacm32drv_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char msacm32drv_export_anchor_0 __asm__("_WAVEMAP_DriverProc@20");
extern char msacm32drv_export_anchor_1 __asm__("_WAVEMAP_widMessage@20");
extern char msacm32drv_export_anchor_2 __asm__("_WAVEMAP_wodMessage@20");
__attribute__((used)) static const void *const msacm32drv_export_anchors[] = {
    &msacm32drv_export_anchor_0,
    &msacm32drv_export_anchor_1,
    &msacm32drv_export_anchor_2,
    0,
};
#elif defined(__x86_64__)
extern char msacm32drv_export_anchor_0 __asm__("WAVEMAP_DriverProc");
extern char msacm32drv_export_anchor_1 __asm__("WAVEMAP_widMessage");
extern char msacm32drv_export_anchor_2 __asm__("WAVEMAP_wodMessage");
__attribute__((used)) static const void *const msacm32drv_export_anchors[] = {
    &msacm32drv_export_anchor_0,
    &msacm32drv_export_anchor_1,
    &msacm32drv_export_anchor_2,
    0,
};
#elif defined(__aarch64__)
extern char msacm32drv_export_anchor_0 __asm__("WAVEMAP_DriverProc");
extern char msacm32drv_export_anchor_1 __asm__("WAVEMAP_widMessage");
extern char msacm32drv_export_anchor_2 __asm__("WAVEMAP_wodMessage");
__attribute__((used)) static const void *const msacm32drv_export_anchors[] = {
    &msacm32drv_export_anchor_0,
    &msacm32drv_export_anchor_1,
    &msacm32drv_export_anchor_2,
    0,
};
#endif
