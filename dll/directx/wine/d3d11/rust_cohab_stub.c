/* d3d11 is Rust (sdk/lib/rust/d3d11-rust); a CMake target needs one TU. */
typedef int d3d11_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char d3d11_export_anchor_0 __asm__("_D3D11CoreCreateDevice@24");
extern char d3d11_export_anchor_1 __asm__("_D3D11CoreRegisterLayers@0");
extern char d3d11_export_anchor_2 __asm__("_D3D11CreateDevice@40");
extern char d3d11_export_anchor_3 __asm__("_D3D11CreateDeviceAndSwapChain@48");
extern char d3d11_export_anchor_4 __asm__("_D3D11On12CreateDevice@40");
__attribute__((used)) static const void *const d3d11_export_anchors[] = {
    &d3d11_export_anchor_0,
    &d3d11_export_anchor_1,
    &d3d11_export_anchor_2,
    &d3d11_export_anchor_3,
    &d3d11_export_anchor_4,
    0,
};
#elif defined(__x86_64__)
extern char d3d11_export_anchor_0 __asm__("D3D11CoreCreateDevice");
extern char d3d11_export_anchor_1 __asm__("D3D11CoreRegisterLayers");
extern char d3d11_export_anchor_2 __asm__("D3D11CreateDevice");
extern char d3d11_export_anchor_3 __asm__("D3D11CreateDeviceAndSwapChain");
extern char d3d11_export_anchor_4 __asm__("D3D11On12CreateDevice");
__attribute__((used)) static const void *const d3d11_export_anchors[] = {
    &d3d11_export_anchor_0,
    &d3d11_export_anchor_1,
    &d3d11_export_anchor_2,
    &d3d11_export_anchor_3,
    &d3d11_export_anchor_4,
    0,
};
#elif defined(__aarch64__)
extern char d3d11_export_anchor_0 __asm__("D3D11CoreCreateDevice");
extern char d3d11_export_anchor_1 __asm__("D3D11CoreRegisterLayers");
extern char d3d11_export_anchor_2 __asm__("D3D11CreateDevice");
extern char d3d11_export_anchor_3 __asm__("D3D11CreateDeviceAndSwapChain");
extern char d3d11_export_anchor_4 __asm__("D3D11On12CreateDevice");
__attribute__((used)) static const void *const d3d11_export_anchors[] = {
    &d3d11_export_anchor_0,
    &d3d11_export_anchor_1,
    &d3d11_export_anchor_2,
    &d3d11_export_anchor_3,
    &d3d11_export_anchor_4,
    0,
};
#endif
