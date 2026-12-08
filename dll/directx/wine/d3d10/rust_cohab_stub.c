/* d3d10 is Rust (sdk/lib/rust/d3d10-rust); a CMake target needs one TU. */
typedef int d3d10_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char d3d10_export_anchor_0 __asm__("_D3D10CompileEffectFromMemory@36");
extern char d3d10_export_anchor_1 __asm__("_D3D10CompileShader@40");
extern char d3d10_export_anchor_2 __asm__("_D3D10CreateDevice@24");
extern char d3d10_export_anchor_3 __asm__("_D3D10CreateDeviceAndSwapChain@32");
extern char d3d10_export_anchor_4 __asm__("_D3D10CreateEffectFromMemory@24");
extern char d3d10_export_anchor_5 __asm__("_D3D10CreateEffectPoolFromMemory@20");
extern char d3d10_export_anchor_6 __asm__("_D3D10CreateStateBlock@12");
extern char d3d10_export_anchor_7 __asm__("_D3D10DisassembleShader@20");
extern char d3d10_export_anchor_8 __asm__("_D3D10GetGeometryShaderProfile@4");
extern char d3d10_export_anchor_9 __asm__("_D3D10GetPixelShaderProfile@4");
extern char d3d10_export_anchor_10 __asm__("_D3D10GetVertexShaderProfile@4");
extern char d3d10_export_anchor_11 __asm__("_D3D10ReflectShader@12");
extern char d3d10_export_anchor_12 __asm__("_D3D10StateBlockMaskDifference@12");
extern char d3d10_export_anchor_13 __asm__("_D3D10StateBlockMaskDisableAll@4");
extern char d3d10_export_anchor_14 __asm__("_D3D10StateBlockMaskDisableCapture@16");
extern char d3d10_export_anchor_15 __asm__("_D3D10StateBlockMaskEnableAll@4");
extern char d3d10_export_anchor_16 __asm__("_D3D10StateBlockMaskEnableCapture@16");
extern char d3d10_export_anchor_17 __asm__("_D3D10StateBlockMaskGetSetting@12");
extern char d3d10_export_anchor_18 __asm__("_D3D10StateBlockMaskIntersect@12");
extern char d3d10_export_anchor_19 __asm__("_D3D10StateBlockMaskUnion@12");
__attribute__((used)) static const void *const d3d10_export_anchors[] = {
    &d3d10_export_anchor_0,
    &d3d10_export_anchor_1,
    &d3d10_export_anchor_2,
    &d3d10_export_anchor_3,
    &d3d10_export_anchor_4,
    &d3d10_export_anchor_5,
    &d3d10_export_anchor_6,
    &d3d10_export_anchor_7,
    &d3d10_export_anchor_8,
    &d3d10_export_anchor_9,
    &d3d10_export_anchor_10,
    &d3d10_export_anchor_11,
    &d3d10_export_anchor_12,
    &d3d10_export_anchor_13,
    &d3d10_export_anchor_14,
    &d3d10_export_anchor_15,
    &d3d10_export_anchor_16,
    &d3d10_export_anchor_17,
    &d3d10_export_anchor_18,
    &d3d10_export_anchor_19,
    0,
};
#elif defined(__x86_64__)
extern char d3d10_export_anchor_0 __asm__("D3D10CompileEffectFromMemory");
extern char d3d10_export_anchor_1 __asm__("D3D10CompileShader");
extern char d3d10_export_anchor_2 __asm__("D3D10CreateDevice");
extern char d3d10_export_anchor_3 __asm__("D3D10CreateDeviceAndSwapChain");
extern char d3d10_export_anchor_4 __asm__("D3D10CreateEffectFromMemory");
extern char d3d10_export_anchor_5 __asm__("D3D10CreateEffectPoolFromMemory");
extern char d3d10_export_anchor_6 __asm__("D3D10CreateStateBlock");
extern char d3d10_export_anchor_7 __asm__("D3D10DisassembleShader");
extern char d3d10_export_anchor_8 __asm__("D3D10GetGeometryShaderProfile");
extern char d3d10_export_anchor_9 __asm__("D3D10GetPixelShaderProfile");
extern char d3d10_export_anchor_10 __asm__("D3D10GetVertexShaderProfile");
extern char d3d10_export_anchor_11 __asm__("D3D10ReflectShader");
extern char d3d10_export_anchor_12 __asm__("D3D10StateBlockMaskDifference");
extern char d3d10_export_anchor_13 __asm__("D3D10StateBlockMaskDisableAll");
extern char d3d10_export_anchor_14 __asm__("D3D10StateBlockMaskDisableCapture");
extern char d3d10_export_anchor_15 __asm__("D3D10StateBlockMaskEnableAll");
extern char d3d10_export_anchor_16 __asm__("D3D10StateBlockMaskEnableCapture");
extern char d3d10_export_anchor_17 __asm__("D3D10StateBlockMaskGetSetting");
extern char d3d10_export_anchor_18 __asm__("D3D10StateBlockMaskIntersect");
extern char d3d10_export_anchor_19 __asm__("D3D10StateBlockMaskUnion");
__attribute__((used)) static const void *const d3d10_export_anchors[] = {
    &d3d10_export_anchor_0,
    &d3d10_export_anchor_1,
    &d3d10_export_anchor_2,
    &d3d10_export_anchor_3,
    &d3d10_export_anchor_4,
    &d3d10_export_anchor_5,
    &d3d10_export_anchor_6,
    &d3d10_export_anchor_7,
    &d3d10_export_anchor_8,
    &d3d10_export_anchor_9,
    &d3d10_export_anchor_10,
    &d3d10_export_anchor_11,
    &d3d10_export_anchor_12,
    &d3d10_export_anchor_13,
    &d3d10_export_anchor_14,
    &d3d10_export_anchor_15,
    &d3d10_export_anchor_16,
    &d3d10_export_anchor_17,
    &d3d10_export_anchor_18,
    &d3d10_export_anchor_19,
    0,
};
#elif defined(__aarch64__)
extern char d3d10_export_anchor_0 __asm__("D3D10CompileEffectFromMemory");
extern char d3d10_export_anchor_1 __asm__("D3D10CompileShader");
extern char d3d10_export_anchor_2 __asm__("D3D10CreateDevice");
extern char d3d10_export_anchor_3 __asm__("D3D10CreateDeviceAndSwapChain");
extern char d3d10_export_anchor_4 __asm__("D3D10CreateEffectFromMemory");
extern char d3d10_export_anchor_5 __asm__("D3D10CreateEffectPoolFromMemory");
extern char d3d10_export_anchor_6 __asm__("D3D10CreateStateBlock");
extern char d3d10_export_anchor_7 __asm__("D3D10DisassembleShader");
extern char d3d10_export_anchor_8 __asm__("D3D10GetGeometryShaderProfile");
extern char d3d10_export_anchor_9 __asm__("D3D10GetPixelShaderProfile");
extern char d3d10_export_anchor_10 __asm__("D3D10GetVertexShaderProfile");
extern char d3d10_export_anchor_11 __asm__("D3D10ReflectShader");
extern char d3d10_export_anchor_12 __asm__("D3D10StateBlockMaskDifference");
extern char d3d10_export_anchor_13 __asm__("D3D10StateBlockMaskDisableAll");
extern char d3d10_export_anchor_14 __asm__("D3D10StateBlockMaskDisableCapture");
extern char d3d10_export_anchor_15 __asm__("D3D10StateBlockMaskEnableAll");
extern char d3d10_export_anchor_16 __asm__("D3D10StateBlockMaskEnableCapture");
extern char d3d10_export_anchor_17 __asm__("D3D10StateBlockMaskGetSetting");
extern char d3d10_export_anchor_18 __asm__("D3D10StateBlockMaskIntersect");
extern char d3d10_export_anchor_19 __asm__("D3D10StateBlockMaskUnion");
__attribute__((used)) static const void *const d3d10_export_anchors[] = {
    &d3d10_export_anchor_0,
    &d3d10_export_anchor_1,
    &d3d10_export_anchor_2,
    &d3d10_export_anchor_3,
    &d3d10_export_anchor_4,
    &d3d10_export_anchor_5,
    &d3d10_export_anchor_6,
    &d3d10_export_anchor_7,
    &d3d10_export_anchor_8,
    &d3d10_export_anchor_9,
    &d3d10_export_anchor_10,
    &d3d10_export_anchor_11,
    &d3d10_export_anchor_12,
    &d3d10_export_anchor_13,
    &d3d10_export_anchor_14,
    &d3d10_export_anchor_15,
    &d3d10_export_anchor_16,
    &d3d10_export_anchor_17,
    &d3d10_export_anchor_18,
    &d3d10_export_anchor_19,
    0,
};
#endif
