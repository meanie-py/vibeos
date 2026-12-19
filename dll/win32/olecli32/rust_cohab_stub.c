/* olecli32 is Rust (sdk/lib/rust/olecli32-rust); a CMake target needs one TU. */
typedef int olecli32_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char olecli32_export_anchor_0 __asm__("_OleCreateFromClip@28");
extern char olecli32_export_anchor_1 __asm__("_OleCreateLinkFromClip@28");
extern char olecli32_export_anchor_2 __asm__("_OleIsDcMeta@4");
extern char olecli32_export_anchor_3 __asm__("_OleQueryCreateFromClip@12");
extern char olecli32_export_anchor_4 __asm__("_OleQueryLinkFromClip@12");
extern char olecli32_export_anchor_5 __asm__("_OleQueryType@8");
extern char olecli32_export_anchor_6 __asm__("_OleRegisterClientDoc@16");
extern char olecli32_export_anchor_7 __asm__("_OleRenameClientDoc@8");
extern char olecli32_export_anchor_8 __asm__("_OleRevokeClientDoc@4");
extern char olecli32_export_anchor_9 __asm__("_OleSavedClientDoc@4");
extern char olecli32_export_anchor_10 __asm__("_OleSetHostNames@12");
__attribute__((used)) static const void *const olecli32_export_anchors[] = {
    &olecli32_export_anchor_0,
    &olecli32_export_anchor_1,
    &olecli32_export_anchor_2,
    &olecli32_export_anchor_3,
    &olecli32_export_anchor_4,
    &olecli32_export_anchor_5,
    &olecli32_export_anchor_6,
    &olecli32_export_anchor_7,
    &olecli32_export_anchor_8,
    &olecli32_export_anchor_9,
    &olecli32_export_anchor_10,
    0,
};
#elif defined(__x86_64__)
extern char olecli32_export_anchor_0 __asm__("OleCreateFromClip");
extern char olecli32_export_anchor_1 __asm__("OleCreateLinkFromClip");
extern char olecli32_export_anchor_2 __asm__("OleIsDcMeta");
extern char olecli32_export_anchor_3 __asm__("OleQueryCreateFromClip");
extern char olecli32_export_anchor_4 __asm__("OleQueryLinkFromClip");
extern char olecli32_export_anchor_5 __asm__("OleQueryType");
extern char olecli32_export_anchor_6 __asm__("OleRegisterClientDoc");
extern char olecli32_export_anchor_7 __asm__("OleRenameClientDoc");
extern char olecli32_export_anchor_8 __asm__("OleRevokeClientDoc");
extern char olecli32_export_anchor_9 __asm__("OleSavedClientDoc");
extern char olecli32_export_anchor_10 __asm__("OleSetHostNames");
__attribute__((used)) static const void *const olecli32_export_anchors[] = {
    &olecli32_export_anchor_0,
    &olecli32_export_anchor_1,
    &olecli32_export_anchor_2,
    &olecli32_export_anchor_3,
    &olecli32_export_anchor_4,
    &olecli32_export_anchor_5,
    &olecli32_export_anchor_6,
    &olecli32_export_anchor_7,
    &olecli32_export_anchor_8,
    &olecli32_export_anchor_9,
    &olecli32_export_anchor_10,
    0,
};
#elif defined(__aarch64__)
extern char olecli32_export_anchor_0 __asm__("OleCreateFromClip");
extern char olecli32_export_anchor_1 __asm__("OleCreateLinkFromClip");
extern char olecli32_export_anchor_2 __asm__("OleIsDcMeta");
extern char olecli32_export_anchor_3 __asm__("OleQueryCreateFromClip");
extern char olecli32_export_anchor_4 __asm__("OleQueryLinkFromClip");
extern char olecli32_export_anchor_5 __asm__("OleQueryType");
extern char olecli32_export_anchor_6 __asm__("OleRegisterClientDoc");
extern char olecli32_export_anchor_7 __asm__("OleRenameClientDoc");
extern char olecli32_export_anchor_8 __asm__("OleRevokeClientDoc");
extern char olecli32_export_anchor_9 __asm__("OleSavedClientDoc");
extern char olecli32_export_anchor_10 __asm__("OleSetHostNames");
__attribute__((used)) static const void *const olecli32_export_anchors[] = {
    &olecli32_export_anchor_0,
    &olecli32_export_anchor_1,
    &olecli32_export_anchor_2,
    &olecli32_export_anchor_3,
    &olecli32_export_anchor_4,
    &olecli32_export_anchor_5,
    &olecli32_export_anchor_6,
    &olecli32_export_anchor_7,
    &olecli32_export_anchor_8,
    &olecli32_export_anchor_9,
    &olecli32_export_anchor_10,
    0,
};
#endif
