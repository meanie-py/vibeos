/* netutils is Rust (sdk/lib/rust/netutils-rust); a CMake target needs one TU. */
typedef int netutils_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char netutils_export_anchor_0 __asm__("_NetApiBufferAllocate@8");
extern char netutils_export_anchor_1 __asm__("_NetApiBufferFree@4");
extern char netutils_export_anchor_2 __asm__("_NetApiBufferReallocate@12");
extern char netutils_export_anchor_3 __asm__("_NetApiBufferSize@8");
__attribute__((used)) static const void *const netutils_export_anchors[] = {
    &netutils_export_anchor_0,
    &netutils_export_anchor_1,
    &netutils_export_anchor_2,
    &netutils_export_anchor_3,
    0,
};
#elif defined(__x86_64__)
extern char netutils_export_anchor_0 __asm__("NetApiBufferAllocate");
extern char netutils_export_anchor_1 __asm__("NetApiBufferFree");
extern char netutils_export_anchor_2 __asm__("NetApiBufferReallocate");
extern char netutils_export_anchor_3 __asm__("NetApiBufferSize");
__attribute__((used)) static const void *const netutils_export_anchors[] = {
    &netutils_export_anchor_0,
    &netutils_export_anchor_1,
    &netutils_export_anchor_2,
    &netutils_export_anchor_3,
    0,
};
#elif defined(__aarch64__)
extern char netutils_export_anchor_0 __asm__("NetApiBufferAllocate");
extern char netutils_export_anchor_1 __asm__("NetApiBufferFree");
extern char netutils_export_anchor_2 __asm__("NetApiBufferReallocate");
extern char netutils_export_anchor_3 __asm__("NetApiBufferSize");
__attribute__((used)) static const void *const netutils_export_anchors[] = {
    &netutils_export_anchor_0,
    &netutils_export_anchor_1,
    &netutils_export_anchor_2,
    &netutils_export_anchor_3,
    0,
};
#endif
