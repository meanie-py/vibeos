/*
 * The cell's D3DX11_SDK_VERSION, for the Rust body.
 *
 * d3dx11_42.dll and d3dx11_43.dll are one C source compiled twice with a different
 * D3DX11_SDK_VERSION (d3dx11.cmake); D3DX11CheckVersion answers with it. The Rust body
 * (sdk/lib/rust/d3dx11_43-rust) is ONE archive linked into both cells, so it reads the
 * version from this constant, which each cell compiles with its own -DD3DX11_SDK_VERSION --
 * as d3dx9_36's sdk_version.c does.
 */

const unsigned int __d3dx11_sdk_version = D3DX11_SDK_VERSION;
