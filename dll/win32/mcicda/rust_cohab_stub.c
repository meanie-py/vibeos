/* mcicda is Rust (sdk/lib/rust/mcicda-rust); a CMake target needs one TU. */
typedef int mcicda_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char mcicda_export_anchor_0 __asm__("_MCICDA_DriverProc@20");
__attribute__((used)) static const void *const mcicda_export_anchors[] = {
    &mcicda_export_anchor_0,
    0,
};
#elif defined(__x86_64__)
extern char mcicda_export_anchor_0 __asm__("MCICDA_DriverProc");
__attribute__((used)) static const void *const mcicda_export_anchors[] = {
    &mcicda_export_anchor_0,
    0,
};
#elif defined(__aarch64__)
extern char mcicda_export_anchor_0 __asm__("MCICDA_DriverProc");
__attribute__((used)) static const void *const mcicda_export_anchors[] = {
    &mcicda_export_anchor_0,
    0,
};
#endif
