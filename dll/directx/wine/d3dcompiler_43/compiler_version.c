/*
 * The cell's D3D_COMPILER_VERSION, for the Rust body.
 *
 * d3dcompiler_33.dll .. d3dcompiler_47.dll are one C source compiled thirteen times with a
 * different D3D_COMPILER_VERSION (d3dcompiler.cmake), and the version picks behaviour: it is
 * handed to vkd3d's compile/reflect entry points, and D3DDisassemble rejects an empty blob
 * only from 46 on. The Rust body (sdk/lib/rust/d3dcompiler_43-rust) is ONE archive linked
 * into all thirteen cells, so it reads the version from this constant, which each cell
 * compiles with its own -DD3D_COMPILER_VERSION -- as d3dx9_36's sdk_version.c does.
 */

const unsigned int __d3dcompiler_version = D3D_COMPILER_VERSION;
