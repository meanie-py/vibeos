/*
 * The cell's D3DX_SDK_VERSION, for the Rust body.
 *
 * d3dx9_24.dll .. d3dx9_43.dll are one C source compiled twenty times with a different
 * D3DX_SDK_VERSION, and the version picks behaviour at compile time (the ID3DXEffect vtable's
 * DeleteParameterBlock/SetRawValue slots, the shader compiler entry point, the default compile
 * flags). The Rust body (sdk/lib/rust/d3dx9_36-rust) is ONE archive linked into all twenty
 * cells, so it reads the version from this constant, which each cell compiles with its own
 * -DD3DX_SDK_VERSION.
 *
 * It also defines the d3dx9 GUIDs the C defined in main.c (`#include "initguid.h"` before
 * d3dx9.h) and the Rust body does not: two of them differ by SDK version, and dxguid's
 * dxguid-mingw.c carries a THIRD IID_ID3DXEffect (0x648b1ceb...) that matches none of
 * them -- without this file every cell silently resolved to it. DEFINE_GUID is selectany
 * and a cell's own objects link before dxguid, so these win, as main.c's did. The #if
 * blocks are copied from sdk/include/psdk/d3dx9effect.h and d3dx9shader.h; keep them in step.
 */

#include <windef.h>
#include <initguid.h>

const unsigned int __d3dx9_sdk_version = D3DX_SDK_VERSION;

#if D3DX_SDK_VERSION <= 25
DEFINE_GUID(IID_ID3DXEffect, 0xd165ccb1, 0x62b0, 0x4a33, 0xb3, 0xfa, 0xa9, 0x23, 0x00, 0x30, 0x5a, 0x11);
#elif D3DX_SDK_VERSION == 26
DEFINE_GUID(IID_ID3DXEffect, 0xc7b17651, 0x5420, 0x490e, 0x8a, 0x7f, 0x92, 0x36, 0x75, 0xa2, 0xd6, 0x87);
#else
DEFINE_GUID(IID_ID3DXEffect, 0xf6ceb4b3, 0x4e4c, 0x40dd, 0xb8, 0x83, 0x8d, 0x8d, 0xe5, 0xea, 0x0c, 0xd5);
#endif

#if D3DX_SDK_VERSION < 43
DEFINE_GUID(IID_ID3DXConstantTable, 0x9dca3190, 0x38b9, 0x4fc3, 0x92, 0xe3, 0x39, 0xc6, 0xdd, 0xfb, 0x35, 0x8b);
#else
DEFINE_GUID(IID_ID3DXConstantTable, 0xab3c758f, 0x093e, 0x4356, 0xb7, 0x62, 0x4d, 0xb1, 0x8f, 0x1b, 0x3a, 0x01);
#endif

DEFINE_GUID(IID_ID3DXFont, 0xd79dbb70, 0x5f21, 0x4d36, 0xbb, 0xc2, 0xff, 0x52, 0x5c, 0x21, 0x3c, 0xdc);
