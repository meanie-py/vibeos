/*
 * The cell's D3DX_SDK_VERSION, for the Rust body.
 *
 * d3dx9_24.dll .. d3dx9_43.dll are one C source compiled twenty times with a different
 * D3DX_SDK_VERSION, and the version picks behaviour at compile time (the ID3DXEffect vtable's
 * DeleteParameterBlock/SetRawValue slots, the shader compiler entry point, the default compile
 * flags). The Rust body (sdk/lib/rust/d3dx9_36-rust) is ONE archive linked into all twenty
 * cells, so it reads the version from this constant, which each cell compiles with its own
 * -DD3DX_SDK_VERSION.
 */

const unsigned int __d3dx9_sdk_version = D3DX_SDK_VERSION;
