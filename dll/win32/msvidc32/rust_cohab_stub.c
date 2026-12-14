/* msvidc32 is Rust (sdk/lib/rust/msvidc32-rust); a CMake target needs one TU. */
typedef int msvidc32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char msvidc32_export_anchor_0 __asm__("_CRAM_DriverProc@20");
__attribute__((used)) static const void *const msvidc32_export_anchors[] = {
    &msvidc32_export_anchor_0,
    0,
};
#elif defined(__x86_64__)
extern char msvidc32_export_anchor_0 __asm__("CRAM_DriverProc");
__attribute__((used)) static const void *const msvidc32_export_anchors[] = {
    &msvidc32_export_anchor_0,
    0,
};
#elif defined(__aarch64__)
extern char msvidc32_export_anchor_0 __asm__("CRAM_DriverProc");
__attribute__((used)) static const void *const msvidc32_export_anchors[] = {
    &msvidc32_export_anchor_0,
    0,
};
#endif
