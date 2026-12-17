/* mciqtz32 is Rust (sdk/lib/rust/mciqtz32-rust); a CMake target needs one TU. */
typedef int mciqtz32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char mciqtz32_export_anchor_0 __asm__("_MCIQTZ_DriverProc@20");
__attribute__((used)) static const void *const mciqtz32_export_anchors[] = {
    &mciqtz32_export_anchor_0,
    0,
};
#elif defined(__x86_64__)
extern char mciqtz32_export_anchor_0 __asm__("MCIQTZ_DriverProc");
__attribute__((used)) static const void *const mciqtz32_export_anchors[] = {
    &mciqtz32_export_anchor_0,
    0,
};
#elif defined(__aarch64__)
extern char mciqtz32_export_anchor_0 __asm__("MCIQTZ_DriverProc");
__attribute__((used)) static const void *const mciqtz32_export_anchors[] = {
    &mciqtz32_export_anchor_0,
    0,
};
#endif
