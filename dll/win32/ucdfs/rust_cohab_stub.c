/* ucdfs is Rust (sdk/lib/rust/ucdfs-rust); a CMake target needs one TU. */
typedef int ucdfs_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char ucdfs_export_anchor_0 __asm__("_CdfsChkdsk@44");
extern char ucdfs_export_anchor_1 __asm__("_CdfsFormat@28");
__attribute__((used)) static const void *const ucdfs_export_anchors[] = {
    &ucdfs_export_anchor_0,
    &ucdfs_export_anchor_1,
    0,
};
#elif defined(__x86_64__)
extern char ucdfs_export_anchor_0 __asm__("CdfsChkdsk");
extern char ucdfs_export_anchor_1 __asm__("CdfsFormat");
__attribute__((used)) static const void *const ucdfs_export_anchors[] = {
    &ucdfs_export_anchor_0,
    &ucdfs_export_anchor_1,
    0,
};
#elif defined(__aarch64__)
extern char ucdfs_export_anchor_0 __asm__("CdfsChkdsk");
extern char ucdfs_export_anchor_1 __asm__("CdfsFormat");
__attribute__((used)) static const void *const ucdfs_export_anchors[] = {
    &ucdfs_export_anchor_0,
    &ucdfs_export_anchor_1,
    0,
};
#endif
