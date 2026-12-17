/* xolehlp is Rust (sdk/lib/rust/xolehlp-rust); a CMake target needs one TU. */
typedef int xolehlp_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char xolehlp_export_anchor_0 __asm__("_DtcGetTransactionManager");
extern char xolehlp_export_anchor_1 __asm__("_DtcGetTransactionManagerExA");
extern char xolehlp_export_anchor_2 __asm__("_DtcGetTransactionManagerExW");
__attribute__((used)) static const void *const xolehlp_export_anchors[] = {
    &xolehlp_export_anchor_0,
    &xolehlp_export_anchor_1,
    &xolehlp_export_anchor_2,
    0,
};
#elif defined(__x86_64__)
extern char xolehlp_export_anchor_0 __asm__("DtcGetTransactionManager");
extern char xolehlp_export_anchor_1 __asm__("DtcGetTransactionManagerExA");
extern char xolehlp_export_anchor_2 __asm__("DtcGetTransactionManagerExW");
__attribute__((used)) static const void *const xolehlp_export_anchors[] = {
    &xolehlp_export_anchor_0,
    &xolehlp_export_anchor_1,
    &xolehlp_export_anchor_2,
    0,
};
#elif defined(__aarch64__)
extern char xolehlp_export_anchor_0 __asm__("DtcGetTransactionManager");
extern char xolehlp_export_anchor_1 __asm__("DtcGetTransactionManagerExA");
extern char xolehlp_export_anchor_2 __asm__("DtcGetTransactionManagerExW");
__attribute__((used)) static const void *const xolehlp_export_anchors[] = {
    &xolehlp_export_anchor_0,
    &xolehlp_export_anchor_1,
    &xolehlp_export_anchor_2,
    0,
};
#endif
