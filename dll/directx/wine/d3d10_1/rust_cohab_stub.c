/* d3d10_1 is Rust (sdk/lib/rust/d3d10_1-rust); a CMake target needs one TU. */
typedef int d3d10_1_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char d3d10_1_export_anchor_0 __asm__("_D3D10CreateDevice1@28");
extern char d3d10_1_export_anchor_1 __asm__("_D3D10CreateDeviceAndSwapChain1@36");
__attribute__((used)) static const void *const d3d10_1_export_anchors[] = {
    &d3d10_1_export_anchor_0,
    &d3d10_1_export_anchor_1,
    0,
};
#elif defined(__x86_64__)
extern char d3d10_1_export_anchor_0 __asm__("D3D10CreateDevice1");
extern char d3d10_1_export_anchor_1 __asm__("D3D10CreateDeviceAndSwapChain1");
__attribute__((used)) static const void *const d3d10_1_export_anchors[] = {
    &d3d10_1_export_anchor_0,
    &d3d10_1_export_anchor_1,
    0,
};
#elif defined(__aarch64__)
extern char d3d10_1_export_anchor_0 __asm__("D3D10CreateDevice1");
extern char d3d10_1_export_anchor_1 __asm__("D3D10CreateDeviceAndSwapChain1");
__attribute__((used)) static const void *const d3d10_1_export_anchors[] = {
    &d3d10_1_export_anchor_0,
    &d3d10_1_export_anchor_1,
    0,
};
#endif
