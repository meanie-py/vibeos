/* l3codeca is Rust (sdk/lib/rust/l3codeca-rust); a CMake target needs one TU. */
typedef int l3codeca_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char l3codeca_export_anchor_0 __asm__("_MPEG3_DriverProc@20");
__attribute__((used)) static const void *const l3codeca_export_anchors[] = {
    &l3codeca_export_anchor_0,
    0,
};
#elif defined(__x86_64__)
extern char l3codeca_export_anchor_0 __asm__("MPEG3_DriverProc");
__attribute__((used)) static const void *const l3codeca_export_anchors[] = {
    &l3codeca_export_anchor_0,
    0,
};
#elif defined(__aarch64__)
extern char l3codeca_export_anchor_0 __asm__("MPEG3_DriverProc");
__attribute__((used)) static const void *const l3codeca_export_anchors[] = {
    &l3codeca_export_anchor_0,
    0,
};
#endif
