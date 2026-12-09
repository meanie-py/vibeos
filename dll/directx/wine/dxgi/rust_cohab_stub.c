/* dxgi is Rust (sdk/lib/rust/dxgi-rust); a CMake target needs one TU. */
typedef int dxgi_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char dxgi_export_anchor_0 __asm__("_CreateDXGIFactory1@8");
extern char dxgi_export_anchor_1 __asm__("_CreateDXGIFactory2@12");
extern char dxgi_export_anchor_2 __asm__("_CreateDXGIFactory@8");
extern char dxgi_export_anchor_3 __asm__("_DXGID3D10CreateDevice@28");
extern char dxgi_export_anchor_4 __asm__("_DXGID3D10RegisterLayers@8");
extern char dxgi_export_anchor_5 __asm__("_DXGIGetDebugInterface1@12");
__attribute__((used)) static const void *const dxgi_export_anchors[] = {
    &dxgi_export_anchor_0,
    &dxgi_export_anchor_1,
    &dxgi_export_anchor_2,
    &dxgi_export_anchor_3,
    &dxgi_export_anchor_4,
    &dxgi_export_anchor_5,
    0,
};
#elif defined(__x86_64__)
extern char dxgi_export_anchor_0 __asm__("CreateDXGIFactory");
extern char dxgi_export_anchor_1 __asm__("CreateDXGIFactory1");
extern char dxgi_export_anchor_2 __asm__("CreateDXGIFactory2");
extern char dxgi_export_anchor_3 __asm__("DXGID3D10CreateDevice");
extern char dxgi_export_anchor_4 __asm__("DXGID3D10RegisterLayers");
extern char dxgi_export_anchor_5 __asm__("DXGIGetDebugInterface1");
__attribute__((used)) static const void *const dxgi_export_anchors[] = {
    &dxgi_export_anchor_0,
    &dxgi_export_anchor_1,
    &dxgi_export_anchor_2,
    &dxgi_export_anchor_3,
    &dxgi_export_anchor_4,
    &dxgi_export_anchor_5,
    0,
};
#elif defined(__aarch64__)
extern char dxgi_export_anchor_0 __asm__("CreateDXGIFactory");
extern char dxgi_export_anchor_1 __asm__("CreateDXGIFactory1");
extern char dxgi_export_anchor_2 __asm__("CreateDXGIFactory2");
extern char dxgi_export_anchor_3 __asm__("DXGID3D10CreateDevice");
extern char dxgi_export_anchor_4 __asm__("DXGID3D10RegisterLayers");
extern char dxgi_export_anchor_5 __asm__("DXGIGetDebugInterface1");
__attribute__((used)) static const void *const dxgi_export_anchors[] = {
    &dxgi_export_anchor_0,
    &dxgi_export_anchor_1,
    &dxgi_export_anchor_2,
    &dxgi_export_anchor_3,
    &dxgi_export_anchor_4,
    &dxgi_export_anchor_5,
    0,
};
#endif
