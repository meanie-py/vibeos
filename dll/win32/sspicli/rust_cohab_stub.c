/* sspicli is Rust (sdk/lib/rust/sspicli-rust); a CMake target needs one TU. */
typedef int sspicli_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char sspicli_export_anchor_0 __asm__("_QueryContextAttributesExW@16");
extern char sspicli_export_anchor_1 __asm__("_SspiEncodeAuthIdentityAsStrings@16");
extern char sspicli_export_anchor_2 __asm__("_SspiEncodeStringsAsAuthIdentity@16");
extern char sspicli_export_anchor_3 __asm__("_SspiFreeAuthIdentity@4");
extern char sspicli_export_anchor_4 __asm__("_SspiLocalFree@4");
extern char sspicli_export_anchor_5 __asm__("_SspiPrepareForCredWrite@28");
extern char sspicli_export_anchor_6 __asm__("_SspiZeroAuthIdentity@4");
__attribute__((used)) static const void *const sspicli_export_anchors[] = {
    &sspicli_export_anchor_0,
    &sspicli_export_anchor_1,
    &sspicli_export_anchor_2,
    &sspicli_export_anchor_3,
    &sspicli_export_anchor_4,
    &sspicli_export_anchor_5,
    &sspicli_export_anchor_6,
    0,
};
#elif defined(__x86_64__)
extern char sspicli_export_anchor_0 __asm__("QueryContextAttributesExW");
extern char sspicli_export_anchor_1 __asm__("SspiEncodeAuthIdentityAsStrings");
extern char sspicli_export_anchor_2 __asm__("SspiEncodeStringsAsAuthIdentity");
extern char sspicli_export_anchor_3 __asm__("SspiFreeAuthIdentity");
extern char sspicli_export_anchor_4 __asm__("SspiLocalFree");
extern char sspicli_export_anchor_5 __asm__("SspiPrepareForCredWrite");
extern char sspicli_export_anchor_6 __asm__("SspiZeroAuthIdentity");
__attribute__((used)) static const void *const sspicli_export_anchors[] = {
    &sspicli_export_anchor_0,
    &sspicli_export_anchor_1,
    &sspicli_export_anchor_2,
    &sspicli_export_anchor_3,
    &sspicli_export_anchor_4,
    &sspicli_export_anchor_5,
    &sspicli_export_anchor_6,
    0,
};
#elif defined(__aarch64__)
extern char sspicli_export_anchor_0 __asm__("QueryContextAttributesExW");
extern char sspicli_export_anchor_1 __asm__("SspiEncodeAuthIdentityAsStrings");
extern char sspicli_export_anchor_2 __asm__("SspiEncodeStringsAsAuthIdentity");
extern char sspicli_export_anchor_3 __asm__("SspiFreeAuthIdentity");
extern char sspicli_export_anchor_4 __asm__("SspiLocalFree");
extern char sspicli_export_anchor_5 __asm__("SspiPrepareForCredWrite");
extern char sspicli_export_anchor_6 __asm__("SspiZeroAuthIdentity");
__attribute__((used)) static const void *const sspicli_export_anchors[] = {
    &sspicli_export_anchor_0,
    &sspicli_export_anchor_1,
    &sspicli_export_anchor_2,
    &sspicli_export_anchor_3,
    &sspicli_export_anchor_4,
    &sspicli_export_anchor_5,
    &sspicli_export_anchor_6,
    0,
};
#endif
