// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_31 {
    pub class: STATE_CLASS,
    pub op: UINT,
    pub name: *const ::core::ffi::c_char,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_32 {
    pub type_: D3DXPARAMETER_TYPE,
    pub elem_size: UINT,
    pub name: *const ::core::ffi::c_char,
}

static mut const_tbl: [C2RustUnnamed_32; 6] = [
        C2RustUnnamed_32 {
            type_: D3DXPT_FLOAT,
            elem_size: (::core::mem::size_of::<::core::ffi::c_float>() as usize)
                .wrapping_mul(4 as usize) as UINT,
            name: b"SCT_VSFLOAT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_32 {
            type_: D3DXPT_BOOL,
            elem_size: ::core::mem::size_of::<BOOL>() as UINT,
            name: b"SCT_VSBOOL\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_32 {
            type_: D3DXPT_INT,
            elem_size: (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(4 as usize) as UINT,
            name: b"SCT_VSINT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_32 {
            type_: D3DXPT_FLOAT,
            elem_size: (::core::mem::size_of::<::core::ffi::c_float>() as usize)
                .wrapping_mul(4 as usize) as UINT,
            name: b"SCT_PSFLOAT\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_32 {
            type_: D3DXPT_BOOL,
            elem_size: ::core::mem::size_of::<BOOL>() as UINT,
            name: b"SCT_PSBOOL\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_32 {
            type_: D3DXPT_INT,
            elem_size: (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                .wrapping_mul(4 as usize) as UINT,
            name: b"SCT_PSINT\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];

static mut parameter_magic_string: [::core::ffi::c_char; 4] = [
    '@' as i32 as ::core::ffi::c_char,
    '!' as i32 as ::core::ffi::c_char,
    '#' as i32 as ::core::ffi::c_char,
    -1i32 as ::core::ffi::c_char,
];

static mut parameter_block_magic_string: [::core::ffi::c_char; 4] = [
    '@' as i32 as ::core::ffi::c_char,
    '!' as i32 as ::core::ffi::c_char,
    '#' as i32 as ::core::ffi::c_char,
    -2i32 as ::core::ffi::c_char,
];

static mut state_table: [C2RustUnnamed_31; 179] = [
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_ZENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_ZENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_FILLMODE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_FILLMODE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_SHADEMODE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_SHADEMODE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_ZWRITEENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_ZWRITEENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_ALPHATESTENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_ALPHATESTENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_LASTPIXEL as ::core::ffi::c_int as UINT,
        name: b"D3DRS_LASTPIXEL\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_SRCBLEND as ::core::ffi::c_int as UINT,
        name: b"D3DRS_SRCBLEND\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_DESTBLEND as ::core::ffi::c_int as UINT,
        name: b"D3DRS_DESTBLEND\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_CULLMODE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_CULLMODE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_ZFUNC as ::core::ffi::c_int as UINT,
        name: b"D3DRS_ZFUNC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_ALPHAREF as ::core::ffi::c_int as UINT,
        name: b"D3DRS_ALPHAREF\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_ALPHAFUNC as ::core::ffi::c_int as UINT,
        name: b"D3DRS_ALPHAFUNC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_DITHERENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_DITHERENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_ALPHABLENDENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_ALPHABLENDENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_FOGENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_FOGENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_SPECULARENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_SPECULARENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_FOGCOLOR as ::core::ffi::c_int as UINT,
        name: b"D3DRS_FOGCOLOR\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_FOGTABLEMODE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_FOGTABLEMODE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_FOGSTART as ::core::ffi::c_int as UINT,
        name: b"D3DRS_FOGSTART\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_FOGEND as ::core::ffi::c_int as UINT,
        name: b"D3DRS_FOGEND\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_FOGDENSITY as ::core::ffi::c_int as UINT,
        name: b"D3DRS_FOGDENSITY\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_RANGEFOGENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_RANGEFOGENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_STENCILENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_STENCILENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_STENCILFAIL as ::core::ffi::c_int as UINT,
        name: b"D3DRS_STENCILFAIL\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_STENCILZFAIL as ::core::ffi::c_int as UINT,
        name: b"D3DRS_STENCILZFAIL\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_STENCILPASS as ::core::ffi::c_int as UINT,
        name: b"D3DRS_STENCILPASS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_STENCILFUNC as ::core::ffi::c_int as UINT,
        name: b"D3DRS_STENCILFUNC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_STENCILREF as ::core::ffi::c_int as UINT,
        name: b"D3DRS_STENCILREF\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_STENCILMASK as ::core::ffi::c_int as UINT,
        name: b"D3DRS_STENCILMASK\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_STENCILWRITEMASK as ::core::ffi::c_int as UINT,
        name: b"D3DRS_STENCILWRITEMASK\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_TEXTUREFACTOR as ::core::ffi::c_int as UINT,
        name: b"D3DRS_TEXTUREFACTOR\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP0 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP0\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP1 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP1\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP2 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP3 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP3\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP4 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP4\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP5 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP5\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP6 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP6\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP7 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP7\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP8 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP8\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP9 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP9\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP10 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP10\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP11 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP11\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP12 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP12\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP13 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP13\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP14 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP14\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_WRAP15 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_WRAP15\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_CLIPPING as ::core::ffi::c_int as UINT,
        name: b"D3DRS_CLIPPING\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_LIGHTING as ::core::ffi::c_int as UINT,
        name: b"D3DRS_LIGHTING\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_AMBIENT as ::core::ffi::c_int as UINT,
        name: b"D3DRS_AMBIENT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_FOGVERTEXMODE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_FOGVERTEXMODE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_COLORVERTEX as ::core::ffi::c_int as UINT,
        name: b"D3DRS_COLORVERTEX\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_LOCALVIEWER as ::core::ffi::c_int as UINT,
        name: b"D3DRS_LOCALVIEWER\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_NORMALIZENORMALS as ::core::ffi::c_int as UINT,
        name: b"D3DRS_NORMALIZENORMALS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_DIFFUSEMATERIALSOURCE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_DIFFUSEMATERIALSOURCE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_SPECULARMATERIALSOURCE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_SPECULARMATERIALSOURCE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_AMBIENTMATERIALSOURCE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_AMBIENTMATERIALSOURCE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_EMISSIVEMATERIALSOURCE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_EMISSIVEMATERIALSOURCE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_VERTEXBLEND as ::core::ffi::c_int as UINT,
        name: b"D3DRS_VERTEXBLEND\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_CLIPPLANEENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_CLIPPLANEENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_POINTSIZE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_POINTSIZE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_POINTSIZE_MIN as ::core::ffi::c_int as UINT,
        name: b"D3DRS_POINTSIZE_MIN\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_POINTSIZE_MAX as ::core::ffi::c_int as UINT,
        name: b"D3DRS_POINTSIZE_MAX\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_POINTSPRITEENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_POINTSPRITEENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_POINTSCALEENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_POINTSCALEENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_POINTSCALE_A as ::core::ffi::c_int as UINT,
        name: b"D3DRS_POINTSCALE_A\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_POINTSCALE_B as ::core::ffi::c_int as UINT,
        name: b"D3DRS_POINTSCALE_B\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_POINTSCALE_C as ::core::ffi::c_int as UINT,
        name: b"D3DRS_POINTSCALE_C\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_MULTISAMPLEANTIALIAS as ::core::ffi::c_int as UINT,
        name: b"D3DRS_MULTISAMPLEANTIALIAS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_MULTISAMPLEMASK as ::core::ffi::c_int as UINT,
        name: b"D3DRS_MULTISAMPLEMASK\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_PATCHEDGESTYLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_PATCHEDGESTYLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_DEBUGMONITORTOKEN as ::core::ffi::c_int as UINT,
        name: b"D3DRS_DEBUGMONITORTOKEN\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_INDEXEDVERTEXBLENDENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_INDEXEDVERTEXBLENDENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_COLORWRITEENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_COLORWRITEENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_TWEENFACTOR as ::core::ffi::c_int as UINT,
        name: b"D3DRS_TWEENFACTOR\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_BLENDOP as ::core::ffi::c_int as UINT,
        name: b"D3DRS_BLENDOP\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_POSITIONDEGREE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_POSITIONDEGREE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_NORMALDEGREE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_NORMALDEGREE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_SCISSORTESTENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_SCISSORTESTENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_SLOPESCALEDEPTHBIAS as ::core::ffi::c_int as UINT,
        name: b"D3DRS_SLOPESCALEDEPTHBIAS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_ANTIALIASEDLINEENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_ANTIALIASEDLINEENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_MINTESSELLATIONLEVEL as ::core::ffi::c_int as UINT,
        name: b"D3DRS_MINTESSELLATIONLEVEL\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_MAXTESSELLATIONLEVEL as ::core::ffi::c_int as UINT,
        name: b"D3DRS_MAXTESSELLATIONLEVEL\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_ADAPTIVETESS_X as ::core::ffi::c_int as UINT,
        name: b"D3DRS_ADAPTIVETESS_X\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_ADAPTIVETESS_Y as ::core::ffi::c_int as UINT,
        name: b"D3DRS_ADAPTIVETESS_Y\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_ADAPTIVETESS_Z as ::core::ffi::c_int as UINT,
        name: b"D3DRS_ADAPTIVETESS_Z\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_ADAPTIVETESS_W as ::core::ffi::c_int as UINT,
        name: b"D3DRS_ADAPTIVETESS_W\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_ENABLEADAPTIVETESSELLATION as ::core::ffi::c_int as UINT,
        name: b"D3DRS_ENABLEADAPTIVETESSELLATION\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_TWOSIDEDSTENCILMODE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_TWOSIDEDSTENCILMODE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_CCW_STENCILFAIL as ::core::ffi::c_int as UINT,
        name: b"D3DRS_CCW_STENCILFAIL\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_CCW_STENCILZFAIL as ::core::ffi::c_int as UINT,
        name: b"D3DRS_CCW_STENCILZFAIL\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_CCW_STENCILPASS as ::core::ffi::c_int as UINT,
        name: b"D3DRS_CCW_STENCILPASS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_CCW_STENCILFUNC as ::core::ffi::c_int as UINT,
        name: b"D3DRS_CCW_STENCILFUNC\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_COLORWRITEENABLE1 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_COLORWRITEENABLE1\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_COLORWRITEENABLE2 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_COLORWRITEENABLE2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_COLORWRITEENABLE3 as ::core::ffi::c_int as UINT,
        name: b"D3DRS_COLORWRITEENABLE3\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_BLENDFACTOR as ::core::ffi::c_int as UINT,
        name: b"D3DRS_BLENDFACTOR\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_SRGBWRITEENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_SRGBWRITEENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_DEPTHBIAS as ::core::ffi::c_int as UINT,
        name: b"D3DRS_DEPTHBIAS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_SEPARATEALPHABLENDENABLE as ::core::ffi::c_int as UINT,
        name: b"D3DRS_SEPARATEALPHABLENDENABLE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_SRCBLENDALPHA as ::core::ffi::c_int as UINT,
        name: b"D3DRS_SRCBLENDALPHA\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_DESTBLENDALPHA as ::core::ffi::c_int as UINT,
        name: b"D3DRS_DESTBLENDALPHA\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_RENDERSTATE as u32),
        op: D3DRS_BLENDOPALPHA as ::core::ffi::c_int as UINT,
        name: b"D3DRS_BLENDOPALPHA\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_COLOROP as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_COLOROP\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_COLORARG0 as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_COLORARG0\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_COLORARG1 as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_COLORARG1\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_COLORARG2 as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_COLORARG2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_ALPHAOP as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_ALPHAOP\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_ALPHAARG0 as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_ALPHAARG0\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_ALPHAARG1 as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_ALPHAARG1\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_ALPHAARG2 as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_ALPHAARG2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_RESULTARG as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_RESULTARG\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_BUMPENVMAT00 as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_BUMPENVMAT00\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_BUMPENVMAT01 as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_BUMPENVMAT01\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_BUMPENVMAT10 as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_BUMPENVMAT10\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_BUMPENVMAT11 as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_BUMPENVMAT11\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_TEXCOORDINDEX as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_TEXCOORDINDEX\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_BUMPENVLSCALE as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_BUMPENVLSCALE\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_BUMPENVLOFFSET as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_BUMPENVLOFFSET\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_TEXTURETRANSFORMFLAGS as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_TEXTURETRANSFORMFLAGS\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURESTAGE as u32),
        op: D3DTSS_CONSTANT as ::core::ffi::c_int as UINT,
        name: b"D3DTSS_CONSTANT\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_NPATCHMODE as u32),
        op: 0 as UINT,
        name: b"NPatchMode\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_FVF as u32),
        op: 0 as UINT,
        name: b"FVF\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TRANSFORM as u32),
        op: D3DTS_PROJECTION as ::core::ffi::c_int as UINT,
        name: b"D3DTS_PROJECTION\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TRANSFORM as u32),
        op: D3DTS_VIEW as ::core::ffi::c_int as UINT,
        name: b"D3DTS_VIEW\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TRANSFORM as u32),
        op: D3DTS_WORLD as UINT,
        name: b"D3DTS_WORLD\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TRANSFORM as u32),
        op: D3DTS_TEXTURE0 as ::core::ffi::c_int as UINT,
        name: b"D3DTS_TEXTURE0\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_MATERIAL as u32),
        op: MT_DIFFUSE as ::core::ffi::c_int as UINT,
        name: b"MaterialDiffuse\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_MATERIAL as u32),
        op: MT_AMBIENT as ::core::ffi::c_int as UINT,
        name: b"MaterialAmbient\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_MATERIAL as u32),
        op: MT_SPECULAR as ::core::ffi::c_int as UINT,
        name: b"MaterialSpecular\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_MATERIAL as u32),
        op: MT_EMISSIVE as ::core::ffi::c_int as UINT,
        name: b"MaterialEmissive\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_MATERIAL as u32),
        op: MT_POWER as ::core::ffi::c_int as UINT,
        name: b"MaterialPower\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHT as u32),
        op: LT_TYPE as ::core::ffi::c_int as UINT,
        name: b"LightType\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHT as u32),
        op: LT_DIFFUSE as ::core::ffi::c_int as UINT,
        name: b"LightDiffuse\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHT as u32),
        op: LT_SPECULAR as ::core::ffi::c_int as UINT,
        name: b"LightSpecular\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHT as u32),
        op: LT_AMBIENT as ::core::ffi::c_int as UINT,
        name: b"LightAmbient\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHT as u32),
        op: LT_POSITION as ::core::ffi::c_int as UINT,
        name: b"LightPosition\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHT as u32),
        op: LT_DIRECTION as ::core::ffi::c_int as UINT,
        name: b"LightDirection\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHT as u32),
        op: LT_RANGE as ::core::ffi::c_int as UINT,
        name: b"LightRange\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHT as u32),
        op: LT_FALLOFF as ::core::ffi::c_int as UINT,
        name: b"LightFallOff\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHT as u32),
        op: LT_ATTENUATION0 as ::core::ffi::c_int as UINT,
        name: b"LightAttenuation0\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHT as u32),
        op: LT_ATTENUATION1 as ::core::ffi::c_int as UINT,
        name: b"LightAttenuation1\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHT as u32),
        op: LT_ATTENUATION2 as ::core::ffi::c_int as UINT,
        name: b"LightAttenuation2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHT as u32),
        op: LT_THETA as ::core::ffi::c_int as UINT,
        name: b"LightTheta\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHT as u32),
        op: LT_PHI as ::core::ffi::c_int as UINT,
        name: b"LightPhi\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_LIGHTENABLE as u32),
        op: 0 as UINT,
        name: b"LightEnable\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_VERTEXSHADER as u32),
        op: 0 as UINT,
        name: b"Vertexshader\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_PIXELSHADER as u32),
        op: 0 as UINT,
        name: b"Pixelshader\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_VSFLOAT as ::core::ffi::c_int as UINT,
        name: b"VertexShaderConstantF\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_VSBOOL as ::core::ffi::c_int as UINT,
        name: b"VertexShaderConstantB\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_VSINT as ::core::ffi::c_int as UINT,
        name: b"VertexShaderConstantI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_VSFLOAT as ::core::ffi::c_int as UINT,
        name: b"VertexShaderConstant\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_VSFLOAT as ::core::ffi::c_int as UINT,
        name: b"VertexShaderConstant1\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_VSFLOAT as ::core::ffi::c_int as UINT,
        name: b"VertexShaderConstant2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_VSFLOAT as ::core::ffi::c_int as UINT,
        name: b"VertexShaderConstant3\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_VSFLOAT as ::core::ffi::c_int as UINT,
        name: b"VertexShaderConstant4\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_PSFLOAT as ::core::ffi::c_int as UINT,
        name: b"PixelShaderConstantF\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_PSBOOL as ::core::ffi::c_int as UINT,
        name: b"PixelShaderConstantB\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_PSINT as ::core::ffi::c_int as UINT,
        name: b"PixelShaderConstantI\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_PSFLOAT as ::core::ffi::c_int as UINT,
        name: b"PixelShaderConstant\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_PSFLOAT as ::core::ffi::c_int as UINT,
        name: b"PixelShaderConstant1\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_PSFLOAT as ::core::ffi::c_int as UINT,
        name: b"PixelShaderConstant2\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_PSFLOAT as ::core::ffi::c_int as UINT,
        name: b"PixelShaderConstant3\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SHADERCONST as u32),
        op: SCT_PSFLOAT as ::core::ffi::c_int as UINT,
        name: b"PixelShaderConstant4\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_TEXTURE as u32),
        op: 0 as UINT,
        name: b"Texture\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SAMPLERSTATE as u32),
        op: D3DSAMP_ADDRESSU as ::core::ffi::c_int as UINT,
        name: b"AddressU\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SAMPLERSTATE as u32),
        op: D3DSAMP_ADDRESSV as ::core::ffi::c_int as UINT,
        name: b"AddressV\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SAMPLERSTATE as u32),
        op: D3DSAMP_ADDRESSW as ::core::ffi::c_int as UINT,
        name: b"AddressW\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SAMPLERSTATE as u32),
        op: D3DSAMP_BORDERCOLOR as ::core::ffi::c_int as UINT,
        name: b"BorderColor\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SAMPLERSTATE as u32),
        op: D3DSAMP_MAGFILTER as ::core::ffi::c_int as UINT,
        name: b"MagFilter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SAMPLERSTATE as u32),
        op: D3DSAMP_MINFILTER as ::core::ffi::c_int as UINT,
        name: b"MinFilter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SAMPLERSTATE as u32),
        op: D3DSAMP_MIPFILTER as ::core::ffi::c_int as UINT,
        name: b"MipFilter\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SAMPLERSTATE as u32),
        op: D3DSAMP_MIPMAPLODBIAS as ::core::ffi::c_int as UINT,
        name: b"MipMapLodBias\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SAMPLERSTATE as u32),
        op: D3DSAMP_MAXMIPLEVEL as ::core::ffi::c_int as UINT,
        name: b"MaxMipLevel\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SAMPLERSTATE as u32),
        op: D3DSAMP_MAXANISOTROPY as ::core::ffi::c_int as UINT,
        name: b"MaxAnisotropy\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SAMPLERSTATE as u32),
        op: D3DSAMP_SRGBTEXTURE as ::core::ffi::c_int as UINT,
        name: b"SRGBTexture\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SAMPLERSTATE as u32),
        op: D3DSAMP_ELEMENTINDEX as ::core::ffi::c_int as UINT,
        name: b"ElementIndex\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SAMPLERSTATE as u32),
        op: D3DSAMP_DMAPOFFSET as ::core::ffi::c_int as UINT,
        name: b"DMAPOffset\0" as *const u8 as *const ::core::ffi::c_char,
    },
    C2RustUnnamed_31 {
        class: (SC_SETSAMPLER as u32),
        op: 0 as UINT,
        name: b"Sampler\0" as *const u8 as *const ::core::ffi::c_char,
    },
];

pub const INT_FLOAT_MULTI: f32 = 255.0;

pub const INT_FLOAT_MULTI_INVERSE: f32 = 1.0 / INT_FLOAT_MULTI;

pub const PARAMETER_FLAG_SHARED: u32 = 1;

pub const INITIAL_POOL_SIZE: u32 = 16;

pub const INITIAL_PARAM_BLOCK_SIZE: u32 = 1024;

pub const SC_LIGHTENABLE: i32 = 0;
pub const SC_FVF: i32 = 1;
pub const SC_LIGHT: i32 = 2;
pub const SC_MATERIAL: i32 = 3;
pub const SC_NPATCHMODE: i32 = 4;
pub const SC_PIXELSHADER: i32 = 5;
pub const SC_RENDERSTATE: i32 = 6;
pub const SC_SETSAMPLER: i32 = 7;
pub const SC_SAMPLERSTATE: i32 = 8;
pub const SC_TEXTURE: i32 = 9;
pub const SC_TEXTURESTAGE: i32 = 10;
pub const SC_TRANSFORM: i32 = 11;
pub const SC_VERTEXSHADER: i32 = 12;
pub const SC_SHADERCONST: i32 = 13;
pub const SC_UNKNOWN: i32 = 14;

pub const MT_DIFFUSE: i32 = 0;
pub const MT_AMBIENT: i32 = 1;
pub const MT_SPECULAR: i32 = 2;
pub const MT_EMISSIVE: i32 = 3;
pub const MT_POWER: i32 = 4;

pub const LT_TYPE: i32 = 0;
pub const LT_DIFFUSE: i32 = 1;
pub const LT_SPECULAR: i32 = 2;
pub const LT_AMBIENT: i32 = 3;
pub const LT_POSITION: i32 = 4;
pub const LT_DIRECTION: i32 = 5;
pub const LT_RANGE: i32 = 6;
pub const LT_FALLOFF: i32 = 7;
pub const LT_ATTENUATION0: i32 = 8;
pub const LT_ATTENUATION1: i32 = 9;
pub const LT_ATTENUATION2: i32 = 10;
pub const LT_THETA: i32 = 11;
pub const LT_PHI: i32 = 12;

pub const SCT_VSFLOAT: i32 = 0;
pub const SCT_VSBOOL: i32 = 1;
pub const SCT_VSINT: i32 = 2;
pub const SCT_PSFLOAT: i32 = 3;
pub const SCT_PSBOOL: i32 = 4;
pub const SCT_PSINT: i32 = 5;

pub const ST_CONSTANT: i32 = 0;
pub const ST_PARAMETER: i32 = 1;
pub const ST_FXLC: i32 = 2;
pub const ST_ARRAY_SELECTOR: i32 = 3;

pub type STATE_TYPE = i32;

pub const INITIAL_SHARED_DATA_SIZE: u32 = 4;

pub const INITIAL_CONST_NAMES_SIZE: u32 = 4;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx_object {
    pub size: u32,
    pub data: *mut core::ffi::c_void,
    pub param: *mut d3dx_parameter,
    pub creation_failed: BOOL,
}
pub type Pd3dx_object = *mut d3dx_object;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx_state {
    pub operation: u32,
    pub index: u32,
    pub type_: STATE_TYPE,
    pub parameter: d3dx_parameter,
    pub referenced_param: *mut d3dx_parameter,
}
pub type Pd3dx_state = *mut d3dx_state;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx_sampler {
    pub state_count: UINT,
    pub states: *mut d3dx_state,
}
pub type Pd3dx_sampler = *mut d3dx_sampler;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx_pass {
    pub name: *mut i8,
    pub state_count: u32,
    pub annotation_count: u32,
    pub states: *mut d3dx_state,
    pub annotations: *mut d3dx_parameter,
    pub update_version: ULONG64,
}
pub type Pd3dx_pass = *mut d3dx_pass;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx_technique {
    pub name: *mut i8,
    pub pass_count: u32,
    pub annotation_count: u32,
    pub annotations: *mut d3dx_parameter,
    pub passes: *mut d3dx_pass,
    pub saved_state: *mut IDirect3DStateBlock9,
}
pub type Pd3dx_technique = *mut d3dx_technique;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx_parameter_block {
    pub magic_string: [i8; 4], // C: ARRAY_SIZE(parameter_block_magic_string), a char[4]
    pub effect: *mut d3dx_effect,
    pub entry: list,
    pub size: usize,
    pub offset: usize,
    pub buffer: *mut BYTE,
}
pub type Pd3dx_parameter_block = *mut d3dx_parameter_block;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx_recorded_parameter {
    pub param: *mut d3dx_parameter,
    pub bytes: u32,
}
pub type Pd3dx_recorded_parameter = *mut d3dx_recorded_parameter;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx_effect {
    pub ID3DXEffect_iface: ID3DXEffect,
    pub ref_: LONG,
    pub technique_count: u32,
    pub object_count: u32,
    pub techniques: *mut d3dx_technique,
    pub objects: *mut d3dx_object,
    pub flags: DWORD,
    pub params: d3dx_parameters_store,
    pub manager: *mut ID3DXEffectStateManager,
    pub device: *mut IDirect3DDevice9,
    pub pool: *mut d3dx_effect_pool,
    pub active_technique: *mut d3dx_technique,
    pub active_pass: *mut d3dx_pass,
    pub started: BOOL,
    pub begin_flags: DWORD,
    pub version_counter: ULONG64,
    pub current_light: [D3DLIGHT9; 8],
    pub light_updated: u32,
    pub current_material: D3DMATERIAL9,
    pub material_updated: BOOL,
    pub parameter_block_list: list,
    pub current_parameter_block: *mut d3dx_parameter_block,
    pub source: *mut i8,
    pub source_size: SIZE_T,
    pub skip_constants_string: *mut i8,
}
pub type Pd3dx_effect = *mut d3dx_effect;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3dx_effect_pool {
    pub ID3DXEffectPool_iface: ID3DXEffectPool,
    pub refcount: LONG,
    pub shared_data: *mut d3dx_shared_data,
    pub size: u32,
    pub version_counter: ULONG64,
}
pub type Pd3dx_effect_pool = *mut d3dx_effect_pool;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ID3DXEffectCompilerImpl {
    pub ID3DXEffectCompiler_iface: ID3DXEffectCompiler,
    pub ref_: LONG,
}
pub type PID3DXEffectCompilerImpl = *mut ID3DXEffectCompilerImpl;

pub type walk_parameter_dep_func =
    Option<unsafe extern "C" fn(data: *mut core::ffi::c_void, param: *mut d3dx_parameter) -> BOOL>;
unsafe extern "C" fn read_u32(ptr: *mut *const core::ffi::c_char) -> u32 {
    let mut u: u32 = 0;
    memcpy(
        core::ptr::addr_of_mut!(u) as *mut core::ffi::c_void,
        *ptr as *const core::ffi::c_void,
        core::mem::size_of::<u32>(),
    );
    *ptr = (*ptr).add(core::mem::size_of::<u32>());
    u
}
unsafe extern "C" fn get_parameter_handle(parameter: *mut d3dx_parameter) -> D3DXHANDLE {
    parameter as D3DXHANDLE
}
unsafe extern "C" fn get_technique_handle(technique: *mut d3dx_technique) -> D3DXHANDLE {
    technique as D3DXHANDLE
}
unsafe extern "C" fn get_pass_handle(pass: *mut d3dx_pass) -> D3DXHANDLE {
    pass as D3DXHANDLE
}
unsafe extern "C" fn get_technique_by_name(effect: *mut d3dx_effect, name: *const ::core::ffi::c_char) -> *mut d3dx_technique {
    let mut i: ::core::ffi::c_uint;
    if name.is_null() {
        return core::ptr::null_mut();
    }
    i = 0;
    while i < (*effect).technique_count {
        if strcmp((*(*effect).techniques.add(i as usize)).name as *const ::core::ffi::c_char, name) == 0 {
            return (*effect).techniques.add(i as usize);
        }
        i = i.wrapping_add(1);
    }
    core::ptr::null_mut()
}
unsafe extern "C" fn get_valid_technique(effect: *mut d3dx_effect, technique: D3DXHANDLE) -> *mut d3dx_technique {
    let mut i: ::core::ffi::c_uint = 0;
    while i < (*effect).technique_count {
        if get_technique_handle((*effect).techniques.add(i as usize)) == technique {
            return (*effect).techniques.add(i as usize);
        }
        i = i.wrapping_add(1);
    }
    get_technique_by_name(effect, technique)
}
unsafe extern "C" fn get_valid_pass(effect: *mut d3dx_effect, pass: D3DXHANDLE) -> *mut d3dx_pass {
    let mut i: ::core::ffi::c_uint = 0;
    let mut k: ::core::ffi::c_uint = 0;
    while i < (*effect).technique_count {
        let technique: *mut d3dx_technique = (*effect).techniques.add(i as usize);
        k = 0;
        while k < (*technique).pass_count {
            if get_pass_handle((*technique).passes.add(k as usize)) == pass {
                return (*technique).passes.add(k as usize);
            }
            k = k.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    core::ptr::null_mut::<d3dx_pass>()
}
unsafe extern "C" fn get_valid_parameter(effect: *mut d3dx_effect, parameter: D3DXHANDLE) -> *mut d3dx_parameter {
    let handle_param: *mut d3dx_parameter = parameter as *mut d3dx_parameter;

    if !handle_param.is_null()
        && strncmp(
            core::ptr::addr_of_mut!((*handle_param).magic_string) as *mut core::ffi::c_char,
            parameter_magic_string.as_ptr() as *const core::ffi::c_char,
            core::mem::size_of_val(&parameter_magic_string) as size_t,
        ) == 0
    {
        return handle_param;
    }

    if ((*effect).flags & (D3DXFX_LARGEADDRESSAWARE as DWORD)) != 0 {
        core::ptr::null_mut::<d3dx_parameter>()
    } else {
        get_parameter_by_name(
            core::ptr::addr_of_mut!((*effect).params),
            core::ptr::null_mut::<d3dx_parameter>(),
            parameter as *const core::ffi::c_char,
        )
    }
}
unsafe extern "C" fn get_valid_parameter_block(handle: D3DXHANDLE) -> *mut d3dx_parameter_block {
    let block: *mut d3dx_parameter_block = handle as *mut d3dx_parameter_block;

    if !block.is_null()
        && strncmp(
            core::ptr::addr_of_mut!((*block).magic_string) as *const core::ffi::c_char,
            core::ptr::addr_of!(parameter_block_magic_string) as *const core::ffi::c_char,
            core::mem::size_of::<[core::ffi::c_char; 4]>() as _,
        ) == 0
    {
        block
    } else {
        core::ptr::null_mut()
    }
}
unsafe extern "C" fn free_state(state: *mut d3dx_state) {
    free_parameter(core::ptr::addr_of_mut!((*state).parameter), (FALSE) as BOOL, (FALSE) as BOOL);
}
unsafe extern "C" fn free_object(object: *mut d3dx_object) {
    free((*object).data);
}
unsafe extern "C" fn free_sampler(sampler: *mut d3dx_sampler) {
    let mut i: UINT;
    i = 0;
    while i < (*sampler).state_count {
        free_state((*sampler).states.add(i as usize));
        i += 1;
    }
    free((*sampler).states as *mut core::ffi::c_void);
}
unsafe extern "C" fn free_parameter_object_data(param: *mut d3dx_parameter, data: *const core::ffi::c_void, bytes: core::ffi::c_uint) {
    let mut i: core::ffi::c_uint = 0;
    let count: core::ffi::c_uint;

    if (*param).class != D3DXPC_OBJECT {
        return;
    }

    if is_param_type_sampler((*param).type_) != 0 {
        count = 1;
    } else {
        count = min!(
            if (*param).element_count != 0 {
                (*param).element_count
            } else {
                1
            },
            bytes / core::mem::size_of::<*mut core::ffi::c_void>() as core::ffi::c_uint,
        );
    }

    while i < count {
        match (*param).type_ {
            D3DXPT_STRING => {
                free(
                    *(data as *mut *mut core::ffi::c_char).offset(i as isize) as *mut core::ffi::c_void,
                );
            }
            D3DXPT_TEXTURE
            | D3DXPT_TEXTURE1D
            | D3DXPT_TEXTURE2D
            | D3DXPT_TEXTURE3D
            | D3DXPT_TEXTURECUBE
            | D3DXPT_PIXELSHADER
            | D3DXPT_VERTEXSHADER => {
                if !(*(data as *mut *mut IUnknown).offset(i as isize)).is_null() {
                    IUnknown_Release(*(data as *mut *mut IUnknown).offset(i as isize));
                }
            }
            D3DXPT_SAMPLER
            | D3DXPT_SAMPLER1D
            | D3DXPT_SAMPLER2D
            | D3DXPT_SAMPLER3D
            | D3DXPT_SAMPLERCUBE => {
                assert!(count == 1);
                free_sampler(data as *mut d3dx_sampler);
                return;
            }
            _ => {
                FIXME!(
                    b"Unhandled type %s\n\0".as_ptr() as PCHAR,
                    debug_d3dxparameter_type((*param).type_),
                );
            }
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn free_parameter_data(param: *mut d3dx_parameter, child: BOOL) {
    if (*param).data.is_null() {
        return;
    }

    if (*param).element_count == 0 {
        free_parameter_object_data(param, (*param).data, (*param).bytes);
    }

    if child == 0 || is_param_type_sampler((*param).type_) != 0 {
        free((*param).data);
    }
}
unsafe extern "C" fn free_parameter(param: *mut d3dx_parameter, element: BOOL, child: BOOL) {
    TRACE!("Free parameter %p, name %s, type %s, element %#x, child %#x.\n", param, (*param).name,
            debug_d3dxparameter_type((*param).type_), element, child);
    let mut i: core::ffi::c_uint;
    if !(*param).param_eval.is_null() {
        d3dx_free_param_eval((*param).param_eval);
    }
    if !(*param).members.is_null() {
        let count: core::ffi::c_uint = if (*param).element_count != 0 {
            (*param).element_count
        } else {
            (*param).member_count
        };
        i = 0;
        while i < count {
            free_parameter(
                (*param).members.add(i as usize),
                ((*param).element_count != 0) as BOOL,
                (TRUE) as BOOL,
            );
            i = i.wrapping_add(1);
        }
        free((*param).members as *mut core::ffi::c_void);
    }
    free((*param).full_name as *mut core::ffi::c_void);
    free_parameter_data(param, child);
    if element == 0 {
        free((*param).name as *mut core::ffi::c_void);
        free((*param).semantic as *mut core::ffi::c_void);
    }
}
unsafe extern "C" fn free_top_level_parameter(param: *mut d3dx_top_level_parameter) {
    if !(*param).annotations.is_null() {
        let mut i: ::core::ffi::c_uint = 0;
        while i < (*param).annotation_count {
            free_parameter(
                (*param).annotations.offset(i as isize) as *mut d3dx_parameter,
                (FALSE) as BOOL,
                (FALSE) as BOOL,
            );
            i = i.wrapping_add(1);
        }
        free((*param).annotations as *mut ::core::ffi::c_void);
    }
    d3dx_pool_release_shared_parameter(param);
    free_parameter(
        &raw mut (*param).param,
        (FALSE) as BOOL,
        (FALSE) as BOOL,
    );
}
unsafe extern "C" fn free_pass(pass: *mut d3dx_pass) {
    TRACE!("Free pass %p\n", pass);
    let mut i: core::ffi::c_uint;

    if pass.is_null() {
        return;
    }

    if !(*pass).annotations.is_null() {
        i = 0;
        while i < (*pass).annotation_count {
            free_parameter((*pass).annotations.add(i as usize), (FALSE) as BOOL, (FALSE) as BOOL);
            i = i.wrapping_add(1);
        }
        free((*pass).annotations as *mut core::ffi::c_void);
        (*pass).annotations = core::ptr::null_mut();
    }

    if !(*pass).states.is_null() {
        i = 0;
        while i < (*pass).state_count {
            free_state((*pass).states.add(i as usize));
            i = i.wrapping_add(1);
        }
        free((*pass).states as *mut core::ffi::c_void);
        (*pass).states = core::ptr::null_mut();
    }

    free((*pass).name as *mut core::ffi::c_void);
    (*pass).name = core::ptr::null_mut();
}
unsafe extern "C" fn free_technique(technique: *mut d3dx_technique) {
    TRACE!("Free technique %p\n", technique);
    let mut i: u32 = 0;

    if technique.is_null() {
        return;
    }

    if !(*technique).saved_state.is_null() {
        IDirect3DStateBlock9_Release((*technique).saved_state);
        (*technique).saved_state = core::ptr::null_mut();
    }

    if !(*technique).annotations.is_null() {
        i = 0;
        while i < (*technique).annotation_count {
            free_parameter(
                (*technique).annotations.add(i as usize),
                (FALSE) as BOOL,
                (FALSE) as BOOL,
            );
            i = i.wrapping_add(1);
        }
        free((*technique).annotations as *mut core::ffi::c_void);
        (*technique).annotations = core::ptr::null_mut();
    }

    if !(*technique).passes.is_null() {
        i = 0;
        while i < (*technique).pass_count {
            free_pass((*technique).passes.add(i as usize));
            i = i.wrapping_add(1);
        }
        free((*technique).passes as *mut core::ffi::c_void);
        (*technique).passes = core::ptr::null_mut();
    }

    free((*technique).name as *mut core::ffi::c_void);
    (*technique).name = core::ptr::null_mut();
}
unsafe extern "C" fn get_recorded_parameter_size(record: *const d3dx_recorded_parameter) -> core::ffi::c_uint {
    (core::mem::size_of::<d3dx_recorded_parameter>()).wrapping_add((*record).bytes as usize) as core::ffi::c_uint
}
unsafe extern "C" fn free_parameter_block(block: *mut d3dx_parameter_block) {
    if block.is_null() {
        return;
    }
    let mut record = (*block).buffer as *mut d3dx_recorded_parameter;
    while (record as *mut BYTE) < (*block).buffer.add((*block).offset) {
        free_parameter_object_data(
            (*record).param,
            record.add(1) as *const core::ffi::c_void,
            (*record).bytes,
        );
        record = (record as *mut BYTE).add(get_recorded_parameter_size(record) as usize) as *mut d3dx_recorded_parameter;
    }
    assert!((record as *mut BYTE) == (*block).buffer.add((*block).offset));
    free((*block).buffer as *mut core::ffi::c_void);
    free(block as *mut core::ffi::c_void);
}
unsafe extern "C" fn param_rb_compare(key: *const core::ffi::c_void, entry: *const rb_entry) -> core::ffi::c_int {
    let name: *const core::ffi::c_char = key as *const core::ffi::c_char;
    let param: *mut d3dx_parameter = WINE_RB_ENTRY_VALUE!(entry, d3dx_parameter, rb_entry);

    strcmp(name, (*param).full_name)
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_init_parameters_store(store: *mut d3dx_parameters_store, count: ::core::ffi::c_uint) -> HRESULT {
    (*store).count = count;
    wine_rb_init(core::ptr::addr_of_mut!((*store).tree), Some(param_rb_compare as unsafe extern "C" fn(*const core::ffi::c_void, *const rb_entry) -> core::ffi::c_int));

    if (*store).count != 0 {
        (*store).parameters = calloc((*store).count as size_t, core::mem::size_of::<d3dx_top_level_parameter>() as size_t) as *mut d3dx_top_level_parameter;
        if (*store).parameters.is_null() {
            return E_OUTOFMEMORY;
        }
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_parameters_store_cleanup(store: *mut d3dx_parameters_store) {
    let mut i: core::ffi::c_uint = 0;
    free((*store).full_name_tmp as *mut core::ffi::c_void);
    if !(*store).parameters.is_null() {
        i = 0;
        while i < (*store).count {
            free_top_level_parameter((*store).parameters.offset(i as isize) as *mut d3dx_top_level_parameter);
            i = i.wrapping_add(1);
        }
        free((*store).parameters as *mut core::ffi::c_void);
        (*store).parameters = core::ptr::null_mut();
    }
}
unsafe extern "C" fn d3dx_effect_cleanup(effect: *mut d3dx_effect) {
    TRACE!("effect %p.\n", effect);
    let mut block: *mut d3dx_parameter_block = core::ptr::null_mut::<d3dx_parameter_block>();
    let mut cursor: *mut d3dx_parameter_block = core::ptr::null_mut::<d3dx_parameter_block>();
    let mut pool: *mut ID3DXEffectPool = core::ptr::null_mut::<ID3DXEffectPool>();
    let mut i: ::core::ffi::c_uint = 0;

    free_parameter_block((*effect).current_parameter_block);
    block = ((*effect).parameter_block_list.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(d3dx_parameter_block, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut d3dx_parameter_block;
    cursor = ((*block).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(d3dx_parameter_block, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut d3dx_parameter_block;
    while &raw mut (*block).entry != &raw mut (*effect).parameter_block_list {
        list_remove(&raw mut (*block).entry);
        free_parameter_block(block);
        block = cursor;
        cursor = ((*block).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(d3dx_parameter_block, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut d3dx_parameter_block;
    }

    d3dx_parameters_store_cleanup(&raw mut (*effect).params);

    if !(*effect).techniques.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while i < (*effect).technique_count {
            free_technique((*effect).techniques.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*effect).techniques as *mut ::core::ffi::c_void);
    }

    if !(*effect).objects.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while i < (*effect).object_count {
            free_object((*effect).objects.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*effect).objects as *mut ::core::ffi::c_void);
    }

    if !(*effect).pool.is_null() {
        pool = &raw mut (*(*effect).pool).ID3DXEffectPool_iface;
        ((*(*pool).lpVtbl).Release.unwrap_unchecked())(pool);
    }

    if !(*effect).manager.is_null() {
        IUnknown_Release((*effect).manager as *mut IUnknown);
    }

    IDirect3DDevice9_Release((*effect).device as *mut IDirect3DDevice9);
    free(effect as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn get_vector(param: *mut d3dx_parameter, vector: *mut D3DXVECTOR4) {
    let mut i: UINT = 0;
    while i < 4 {
        if i < (*param).columns {
            set_number((vector as *mut FLOAT).add(i as usize) as *mut core::ffi::c_void, D3DXPT_FLOAT, ((*param).data as *mut DWORD).add(i as usize) as *const core::ffi::c_void, (*param).type_);
        } else {
            *(vector as *mut FLOAT).add(i as usize) = 0.0f32;
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn set_vector(param: *mut d3dx_parameter, vector: *const D3DXVECTOR4, dst_data: *mut ::core::ffi::c_void) {
    let mut i: UINT = 0;
    while i < (*param).columns {
        set_number(
            (dst_data as *mut FLOAT).offset(i as isize) as *mut ::core::ffi::c_void,
            (*param).type_,
            (vector as *mut FLOAT).offset(i as isize) as *const ::core::ffi::c_void,
            D3DXPT_FLOAT,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn get_matrix(param: *mut d3dx_parameter, matrix: *mut D3DXMATRIX, transpose: BOOL) {
    let mut i: UINT = 0;
    let mut k: UINT;
    while i < 4 {
        k = 0;
        while k < 4 {
            let base = core::ptr::addr_of_mut!((*matrix).__bindgen_anon_1.m) as *mut FLOAT;
            let tmp: *mut FLOAT = if transpose != 0 {
                base.add((k * 4 + i) as usize)
            } else {
                base.add((i * 4 + k) as usize)
            };
            if i < (*param).rows && k < (*param).columns {
                set_number(
                    tmp as *mut core::ffi::c_void,
                    D3DXPT_FLOAT,
                    ((*param).data as *mut DWORD).add((i * (*param).columns + k) as usize) as *const core::ffi::c_void,
                    (*param).type_,
                );
            } else {
                *tmp = 0.0f32 as FLOAT;
            }
            k += 1;
        }
        i += 1;
    }
}
unsafe extern "C" fn set_matrix(param: *mut d3dx_parameter, matrix: *const D3DXMATRIX, dst_data: *mut core::ffi::c_void) {
    let mut i: UINT = 0;
    let mut k: UINT = 0;

    if (*param).type_ as core::ffi::c_uint == D3DXPT_FLOAT as core::ffi::c_uint {
        if (*param).columns == 4 as UINT {
            memcpy(
                dst_data,
                (*matrix).__bindgen_anon_1.m.as_ptr() as *const core::ffi::c_void,
                ((*param).rows.wrapping_mul(4 as UINT) as usize)
                    .wrapping_mul(core::mem::size_of::<f32>()),
            );
        } else {
            i = 0 as UINT;
            while i < (*param).rows {
                memcpy(
                    (dst_data as *mut f32).add((i.wrapping_mul((*param).columns)) as usize)
                        as *mut core::ffi::c_void,
                    (*matrix).__bindgen_anon_1.m.as_ptr().add(i as usize) as *const core::ffi::c_void,
                    ((*param).columns as usize).wrapping_mul(core::mem::size_of::<f32>()),
                );
                i = i.wrapping_add(1);
            }
        }
        return;
    }

    i = 0 as UINT;
    while i < (*param).rows {
        k = 0 as UINT;
        while k < (*param).columns {
            set_number(
                (dst_data as *mut FLOAT).add((i.wrapping_mul((*param).columns).wrapping_add(k)) as usize)
                    as *mut core::ffi::c_void,
                (*param).type_,
                core::ptr::addr_of!((*matrix).__bindgen_anon_1.m[i as usize][k as usize])
                    as *const core::ffi::c_void,
                D3DXPT_FLOAT,
            );
            k = k.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn set_matrix_transpose(param: *mut d3dx_parameter, matrix: *const D3DXMATRIX, dst_data: *mut core::ffi::c_void) {
    let mut i: UINT = 0;
    let mut k: UINT = 0;

    while i < (*param).rows {
        k = 0;
        while k < (*param).columns {
            set_number(
                (dst_data as *mut FLOAT).add(i.wrapping_mul((*param).columns).wrapping_add(k) as usize) as *mut core::ffi::c_void,
                (*param).type_,
                &(*matrix).__bindgen_anon_1.m[k as usize][i as usize] as *const FLOAT as *const core::ffi::c_void,
                D3DXPT_FLOAT,
            );
            k = k.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn set_string(param_data: *mut PCHAR, string: PCSTR) -> HRESULT {
    free(*param_data as *mut core::ffi::c_void);
    *param_data = strdup(string as *mut core::ffi::c_char);
    if (*param_data).is_null() {
        ERR!(b"Out of memory.\n\0".as_ptr() as PCHAR);
        return E_OUTOFMEMORY;
    }
    D3D_OK
}
unsafe extern "C" fn set_value(param: *mut d3dx_parameter, data: *const core::ffi::c_void, mut bytes: u32, dst_data: *mut core::ffi::c_void) -> HRESULT {
    let mut i: u32 = 0;
    bytes = min!(bytes, (*param).bytes);
    let count: u32 = min!(
        if (*param).element_count != 0 { (*param).element_count } else { 1 },
        bytes / core::mem::size_of::<*mut core::ffi::c_void>() as u32,
    );

    match (*param).type_ as u32 {
        D3DXPT_TEXTURE | D3DXPT_TEXTURE1D | D3DXPT_TEXTURE2D | D3DXPT_TEXTURE3D | D3DXPT_TEXTURECUBE => {
            i = 0;
            while i < count {
                let old_texture: *mut IUnknown = *(dst_data as *mut *mut IUnknown).offset(i as isize);
                let new_texture: *mut IUnknown = *(data as *const *mut IUnknown).offset(i as isize);

                if new_texture != old_texture {
                    if !new_texture.is_null() {
                        IUnknown_AddRef(new_texture);
                    }
                    if !old_texture.is_null() {
                        IUnknown_Release(old_texture);
                    }
                }
                i += 1;
            }
            TRACE!("Copy %u bytes.\n", bytes);
            memcpy(dst_data, data, bytes as usize);
        }
        D3DXPT_VOID | D3DXPT_BOOL | D3DXPT_INT | D3DXPT_FLOAT => {
            TRACE!("Copy %u bytes.\n", bytes);
            memcpy(dst_data, data, bytes as usize);
        }
        D3DXPT_STRING => {
            i = 0;
            while i < count {
                let hr: HRESULT = set_string(
                    (dst_data as *mut PCHAR).offset(i as isize),
                    *(data as *const PCSTR).offset(i as isize),
                );
                if hr < 0 {
                    return hr;
                }
                i += 1;
            }
        }
        _ => {
            FIXME!("Unhandled type %s.\n", debug_d3dxparameter_type((*param).type_));
        }
    }

    return D3D_OK;
}
unsafe extern "C" fn get_parameter_element_by_name(
    store: *mut d3dx_parameters_store,
    parameter: *mut d3dx_parameter,
    name: *const core::ffi::c_char,
) -> *mut d3dx_parameter {
    TRACE!("parameter %p, name %s\n", parameter, debugstr_a(name));
    let element: UINT;
    let temp_parameter: *mut d3dx_parameter;
    let mut part: *const core::ffi::c_char;

    if name.is_null() || *name == 0 {
        return core::ptr::null_mut();
    }

    element = atoi(name) as UINT;
    part = (strchr(name, b']' as core::ffi::c_int) as *const core::ffi::c_char)
        .offset(1 as isize);

    if part.offset_from(name) as isize > 1 as isize
        && (*parameter).element_count > element
    {
        temp_parameter = (*parameter).members.add(element as usize);

        let c = *part;
        part = part.add(1);
        match c as core::ffi::c_int {
            46 => return get_parameter_by_name(store, temp_parameter, part),
            0 => return temp_parameter,
            _ => {}
        }
    }

    core::ptr::null_mut()
}
unsafe extern "C" fn get_annotation_by_name(
    effect: *mut d3dx_effect,
    count: UINT,
    annotations: *mut d3dx_parameter,
    name: *const core::ffi::c_char,
) -> *mut d3dx_parameter {
    TRACE!("count %u, annotations %p, name %s\n", count, annotations, debugstr_a(name));
    let mut i: UINT;
    let mut length: UINT;
    let mut temp_parameter: *mut d3dx_parameter;
    let mut part: *const core::ffi::c_char;

    if name.is_null() || *name == 0 {
        return core::ptr::null_mut();
    }

    length = strcspn(name, b"[.@\0".as_ptr() as *const core::ffi::c_char) as UINT;
    part = name.add(length as usize);

    i = 0;
    while i < count {
        temp_parameter = annotations.add(i as usize);

        if strcmp((*temp_parameter).name, name) == 0 {
            TRACE!("Returning annotation %p\n", temp_parameter);
            return temp_parameter;
        } else if strlen((*temp_parameter).name) == length as usize
            && strncmp((*temp_parameter).name, name, length as usize) == 0
        {
            let fresh = part;
            part = part.add(1);
            match *fresh as i32 {
                46 => {
                    return get_parameter_by_name(
                        core::ptr::addr_of_mut!((*effect).params),
                        temp_parameter,
                        part,
                    );
                }
                91 => {
                    return get_parameter_element_by_name(
                        core::ptr::addr_of_mut!((*effect).params),
                        temp_parameter,
                        part,
                    );
                }
                _ => {
                    part = part.sub(1);
                }
            }
        }
        i = i.wrapping_add(1);
    }

    core::ptr::null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn get_parameter_by_name(store: *mut d3dx_parameters_store, parameter: *mut d3dx_parameter, name: *const ::core::ffi::c_char) -> *mut d3dx_parameter {
    let mut temp_parameter: *mut d3dx_parameter;
    let mut name_len: core::ffi::c_uint;
    let mut param_name_len: core::ffi::c_uint;
    let mut i: core::ffi::c_uint;
    let mut count: core::ffi::c_uint;
    let mut length: core::ffi::c_uint;
    let mut full_name_size: core::ffi::c_uint;
    let mut part: *const core::ffi::c_char;
    let mut full_name: *mut core::ffi::c_char;

    if name.is_null() || *name == 0 {
        return core::ptr::null_mut();
    }

    if parameter.is_null() {
        let entry = wine_rb_get(&raw mut (*store).tree, name as *const core::ffi::c_void);
        if !entry.is_null() {
            return (entry as *mut core::ffi::c_char).offset(-104isize) as *mut d3dx_parameter;
        }
        return core::ptr::null_mut();
    }

    if !(*parameter).full_name.is_null() {
        name_len = strlen(name) as core::ffi::c_uint;
        param_name_len = strlen((*parameter).full_name) as core::ffi::c_uint;
        full_name_size = name_len
            .wrapping_add(param_name_len)
            .wrapping_add(2 as core::ffi::c_uint);
        if (*store).full_name_tmp_size < full_name_size {
            full_name = realloc(
                (*store).full_name_tmp as *mut core::ffi::c_void,
                full_name_size as usize,
            ) as *mut core::ffi::c_char;
            if full_name.is_null() {
                ERR!(b"Out of memory.\n\0".as_ptr() as *const core::ffi::c_char);
                return core::ptr::null_mut();
            }
            (*store).full_name_tmp = full_name;
            (*store).full_name_tmp_size = full_name_size;
        } else {
            full_name = (*store).full_name_tmp;
        }

        memcpy(
            full_name as *mut core::ffi::c_void,
            (*parameter).full_name as *const core::ffi::c_void,
            param_name_len as usize,
        );
        *full_name.offset(param_name_len as isize) = b'.' as core::ffi::c_char;
        memcpy(
            full_name
                .offset(param_name_len as isize)
                .offset(1 as isize) as *mut core::ffi::c_void,
            name as *const core::ffi::c_void,
            name_len as usize,
        );
        *full_name.offset(
            param_name_len
                .wrapping_add(1 as core::ffi::c_uint)
                .wrapping_add(name_len) as isize,
        ) = 0 as core::ffi::c_char;

        let entry = wine_rb_get(
            &raw mut (*store).tree,
            full_name as *const core::ffi::c_void,
        );
        if !entry.is_null() {
            return (entry as *mut core::ffi::c_char).offset(-104isize) as *mut d3dx_parameter;
        }
        return core::ptr::null_mut();
    }

    /* Pass / technique annotations are not stored in the parameters tree,
     * do a linear search. */
    count = (*parameter).member_count;

    length = strcspn(name, b"[.\0".as_ptr() as *const core::ffi::c_char) as core::ffi::c_uint;
    part = name.offset(length as isize);

    i = 0 as core::ffi::c_uint;
    while i < count {
        temp_parameter = (*parameter).members.offset(i as isize);

        if strcmp((*temp_parameter).name, name) == 0 {
            TRACE!("Returning parameter %p\n", temp_parameter);
            return temp_parameter;
        } else if strlen((*temp_parameter).name) == length as usize
            && strncmp((*temp_parameter).name, name, length as usize) == 0
        {
            let fresh = part;
            part = part.offset(1);
            match *fresh as core::ffi::c_int {
                46 => {
                    return get_parameter_by_name(store, temp_parameter, part);
                }
                91 => {
                    return get_parameter_element_by_name(store, temp_parameter, part);
                }
                _ => {
                    part = part.offset(-1);
                    FIXME!(
                        b"Unhandled case \"%c\"\n\0".as_ptr() as *const core::ffi::c_char,
                        *part as core::ffi::c_int,
                    );
                }
            }
        }
        i = i.wrapping_add(1);
    }

    return core::ptr::null_mut();
}
unsafe extern "C" fn d3dx9_effect_version(major: DWORD, minor: DWORD) -> DWORD {
    (0xfeff0000 | ((major) << 8) | (minor))
}
unsafe extern "C" fn d3dx9_get_param_value_ptr(pass: *mut d3dx_pass, state: *mut d3dx_state, param_value: *mut *mut ::core::ffi::c_void, out_param: *mut *mut d3dx_parameter, update_all: BOOL, param_dirty: *mut BOOL) -> HRESULT {
    let mut param: *mut d3dx_parameter = &raw mut (*state).parameter;
    *param_value = core::ptr::null_mut();
    *out_param = core::ptr::null_mut();
    *param_dirty = (FALSE as i32);
    's_290: {
        match ((*state).type_ as ::core::ffi::c_uint) as i32 {
            ST_PARAMETER => {
                param = (*state).referenced_param;
                *param_dirty = is_param_dirty(param, (*pass).update_version);
                *out_param = param;
                *param_value = (*param).data;
                return D3D_OK;
            }
            ST_CONSTANT => {
                *out_param = param;
                *param_value = (*param).data;
                return D3D_OK;
            }
            ST_ARRAY_SELECTOR => {
                let mut array_idx: ::core::ffi::c_uint = 0;
                static mut array_idx_param: d3dx_parameter = unsafe { d3dx_parameter {
                    magic_string: ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(
                        *b"\0\0\0\0",
                    ),
                    top_level_param: ::core::ptr::null::<d3dx_top_level_parameter>()
                        as *mut d3dx_top_level_parameter,
                    param_eval: ::core::ptr::null::<d3dx_param_eval>() as *mut d3dx_param_eval,
                    name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
                    data: core::ptr::null_mut(),
                    class: D3DXPC_SCALAR,
                    type_: D3DXPT_INT,
                    rows: 1,
                    columns: 1,
                    element_count: 0,
                    member_count: 0,
                    flags: 0,
                    bytes: ::core::mem::size_of::<::core::ffi::c_uint>() as ::core::ffi::c_uint,
                    object_id: 0,
                    members: ::core::ptr::null::<d3dx_parameter>() as *mut d3dx_parameter,
                    semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
                    full_name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
                    rb_entry: rb_entry {
                        parent: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
                        left: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
                        right: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
                        flags: 0,
                    },
                } };
                let mut hr: HRESULT = 0;
                let mut ref_param: *mut d3dx_parameter = core::ptr::null_mut::<d3dx_parameter>();
                let mut selected_param: *mut d3dx_parameter = core::ptr::null_mut::<d3dx_parameter>();
                if (*param).param_eval.is_null() {
                    FIXME!("Preshader structure is null.\n");
                    return D3DERR_INVALIDCALL;
                }
                if is_param_eval_input_dirty((*param).param_eval, (*pass).update_version) != 0 {
                    hr = d3dx_evaluate_parameter(
                        (*param).param_eval,
                        &raw const array_idx_param,
                        &raw mut array_idx as *mut ::core::ffi::c_void,
                    );
                    if hr < 0 {
                        return hr;
                    }
                } else {
                    array_idx = (*state).index;
                }
                ref_param = (*state).referenced_param;
                TRACE!("Array index %u, stored array index %u, element_count %u.\n", array_idx, (*state).index, (*ref_param).element_count);
                if array_idx == !(0) {
                    WARN!("Array index is -1, setting to 0.\n");
                    array_idx = 0;
                }
                if array_idx >= (*ref_param).element_count {
                    WARN!("Computed array index %u is larger than array size %u.\n", array_idx, (*ref_param).element_count);
                    return E_FAIL;
                }
                selected_param = (*ref_param).members.offset(array_idx as isize) as *mut d3dx_parameter;
                *param_dirty = ((*state).index != array_idx
                    || is_param_dirty(selected_param, (*pass).update_version) != 0)
                    as ::core::ffi::c_int as BOOL;
                (*state).index = array_idx;
                *param_value = (*selected_param).data;
                *out_param = selected_param;
                return D3D_OK;
            }
            ST_FXLC => {
                if !(*param).param_eval.is_null() {
                    *out_param = param;
                    *param_value = (*param).data;
                    if update_all != 0
                        || is_param_eval_input_dirty((*param).param_eval, (*pass).update_version) != 0
                    {
                        *param_dirty = (TRUE as i32);
                        return d3dx_evaluate_parameter((*param).param_eval, param, *param_value);
                    } else {
                        return D3D_OK;
                    }
                } else {
                    FIXME!("No preshader for FXLC parameter.\n");
                    return D3DERR_INVALIDCALL;
                }
            }
            _ => {
                break 's_290;
            }
        }
    }
    return E_NOTIMPL;
}
unsafe extern "C" fn get_annotation_from_object(effect: *mut d3dx_effect, object: D3DXHANDLE, annotations: *mut *mut d3dx_parameter) -> u32 {
    let param: *mut d3dx_parameter = get_valid_parameter(effect, object);
    let pass: *mut d3dx_pass = get_valid_pass(effect, object);
    let technique: *mut d3dx_technique = get_valid_technique(effect, object);

    if !pass.is_null() {
        *annotations = (*pass).annotations;
        return (*pass).annotation_count;
    } else if !technique.is_null() {
        *annotations = (*technique).annotations;
        return (*technique).annotation_count;
    } else if !param.is_null() {
        if is_top_level_parameter(param) != 0 {
            let top_param: *mut d3dx_top_level_parameter = top_level_parameter_from_parameter(param);

            *annotations = (*top_param).annotations;
            return (*top_param).annotation_count;
        } else {
            *annotations = core::ptr::null_mut();
            return 0;
        }
    } else {
        FIXME!("Functions are not handled, yet!\n");
        return 0;
    }
}
unsafe extern "C" fn walk_parameter_tree(
    param: *mut d3dx_parameter,
    param_func: walk_parameter_dep_func,
    data: *mut core::ffi::c_void,
) -> BOOL {
    let mut i: core::ffi::c_uint;
    let member_count: core::ffi::c_uint;

    if param_func.unwrap_unchecked()(data, param) != 0 {
        return (TRUE) as BOOL;
    }

    member_count = if (*param).element_count != 0 {
        (*param).element_count
    } else {
        (*param).member_count
    };
    i = 0;
    while i < member_count {
        if walk_parameter_tree((*param).members.add(i as usize), param_func, data) != 0 {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    (FALSE as i32)
}
unsafe extern "C" fn get_version_counter_ptr(effect: *mut d3dx_effect) -> *mut ULONG64 {
    if !(*effect).pool.is_null() {
        core::ptr::addr_of_mut!((*(*effect).pool).version_counter)
    } else {
        core::ptr::addr_of_mut!((*effect).version_counter)
    }
}
unsafe extern "C" fn next_effect_update_version(effect: *mut d3dx_effect) -> ULONG64 {
    return next_update_version(get_version_counter_ptr(effect));
}
unsafe extern "C" fn record_parameter(effect: *mut d3dx_effect, param: *mut d3dx_parameter, bytes: core::ffi::c_uint) -> *mut core::ffi::c_void {
    let block: *mut d3dx_parameter_block = (*effect).current_parameter_block;
    let mut new_record: d3dx_recorded_parameter = d3dx_recorded_parameter {
        param: core::ptr::null_mut(),
        bytes: 0,
    };
    let mut record: *mut d3dx_recorded_parameter = core::ptr::null_mut();
    let mut new_size: core::ffi::c_uint;
    let mut alloc_size: core::ffi::c_uint;

    new_record.param = param;
    new_record.bytes = bytes;
    new_size = (*block).offset.wrapping_add(get_recorded_parameter_size(&new_record) as usize) as core::ffi::c_uint;

    if new_size as usize > (*block).size {
        let mut new_alloc: *mut BYTE = core::ptr::null_mut();

        alloc_size = max!(
            (*block).size.wrapping_mul(2 as usize),
            max!(new_size as usize, INITIAL_PARAM_BLOCK_SIZE as usize),
        ) as core::ffi::c_uint;
        new_alloc = realloc((*block).buffer as *mut core::ffi::c_void, alloc_size as usize) as *mut BYTE;
        if new_alloc.is_null() {
            ERR!(b"Out of memory.\n\0".as_ptr() as PCHAR);
            return (*param).data;
        }
        memset(
            new_alloc.add((*block).size) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            (alloc_size as usize).wrapping_sub((*block).size),
        );

        (*block).size = alloc_size as usize;
        (*block).buffer = new_alloc;
    }
    record = (*block).buffer.add((*block).offset) as *mut d3dx_recorded_parameter;
    *record = new_record;
    (*block).offset = new_size as usize;
    return record.offset(1 as isize) as *mut core::ffi::c_void;
}
unsafe extern "C" fn set_dirty(param: *mut d3dx_parameter) {
    let top_param: *mut d3dx_top_level_parameter = (*param).top_level_param;
    let mut shared_data: *mut d3dx_shared_data;
    let mut new_update_version: ULONG64;

    if top_param.is_null() {
        return;
    }

    new_update_version = next_update_version((*top_param).version_counter);
    shared_data = (*top_param).shared_data;
    if !shared_data.is_null() {
        (*shared_data).update_version = new_update_version;
    } else {
        (*top_param).update_version = new_update_version;
    }
}
unsafe extern "C" fn param_get_data_and_dirtify(effect: *mut d3dx_effect, param: *mut d3dx_parameter, bytes: core::ffi::c_uint, value_changed: BOOL) -> *mut core::ffi::c_void {
    assert!(bytes <= (*param).bytes);

    if value_changed != 0 && (*effect).current_parameter_block.is_null() {
        set_dirty(param);
    }

    if !(*effect).current_parameter_block.is_null() {
        record_parameter(effect, param, bytes)
    } else {
        (*param).data
    }
}
unsafe extern "C" fn d3dx9_set_light_parameter(op: LIGHT_TYPE, light: *mut D3DLIGHT9, value: *mut core::ffi::c_void) {
    static LIGHT_TBL: [(u32, &[u8]); 13] = [
        (FIELD_OFFSET!(D3DLIGHT9, Type) as u32, b"LC_TYPE\0"),
        (FIELD_OFFSET!(D3DLIGHT9, Diffuse) as u32, b"LT_DIFFUSE\0"),
        (FIELD_OFFSET!(D3DLIGHT9, Specular) as u32, b"LT_SPECULAR\0"),
        (FIELD_OFFSET!(D3DLIGHT9, Ambient) as u32, b"LT_AMBIENT\0"),
        (FIELD_OFFSET!(D3DLIGHT9, Position) as u32, b"LT_POSITION\0"),
        (FIELD_OFFSET!(D3DLIGHT9, Direction) as u32, b"LT_DIRECTION\0"),
        (FIELD_OFFSET!(D3DLIGHT9, Range) as u32, b"LT_RANGE\0"),
        (FIELD_OFFSET!(D3DLIGHT9, Falloff) as u32, b"LT_FALLOFF\0"),
        (FIELD_OFFSET!(D3DLIGHT9, Attenuation0) as u32, b"LT_ATTENUATION0\0"),
        (FIELD_OFFSET!(D3DLIGHT9, Attenuation1) as u32, b"LT_ATTENUATION1\0"),
        (FIELD_OFFSET!(D3DLIGHT9, Attenuation2) as u32, b"LT_ATTENUATION2\0"),
        (FIELD_OFFSET!(D3DLIGHT9, Theta) as u32, b"LT_THETA\0"),
        (FIELD_OFFSET!(D3DLIGHT9, Phi) as u32, b"LT_PHI\0"),
    ];
    match (op as u32) as i32 {
        LT_TYPE => {
            WINE_TRACE!("LT_TYPE %u.\n", *(value as *mut D3DLIGHTTYPE) as core::ffi::c_uint);
            (*light).Type = *(value as *mut D3DLIGHTTYPE);
        }
        LT_DIFFUSE | LT_SPECULAR | LT_AMBIENT => {
            let c: D3DCOLORVALUE = *(value as *mut D3DCOLORVALUE);
            WINE_TRACE!("%s (%.8e %.8e %.8e %.8e).\n", LIGHT_TBL[op as usize].1.as_ptr() as *const core::ffi::c_char, c.r as core::ffi::c_double, c.g as core::ffi::c_double, c.b as core::ffi::c_double, c.a as core::ffi::c_double);
            *((light as *mut BYTE).add(LIGHT_TBL[op as usize].0 as usize) as *mut D3DCOLORVALUE) = c;
        }
        LT_POSITION | LT_DIRECTION => {
            let v: D3DVECTOR = *(value as *mut D3DVECTOR);
            WINE_TRACE!("%s (%.8e %.8e %.8e).\n", LIGHT_TBL[op as usize].1.as_ptr() as *const core::ffi::c_char, v.x as core::ffi::c_double, v.y as core::ffi::c_double, v.z as core::ffi::c_double);
            *((light as *mut BYTE).add(LIGHT_TBL[op as usize].0 as usize) as *mut D3DVECTOR) = v;
        }
        LT_RANGE | LT_FALLOFF | LT_ATTENUATION0
        | LT_ATTENUATION1 | LT_ATTENUATION2 | LT_THETA
        | LT_PHI => {
            let v_0: core::ffi::c_float = *(value as *mut core::ffi::c_float);
            WINE_TRACE!("%s %.8e.\n", LIGHT_TBL[op as usize].1.as_ptr() as *const core::ffi::c_char, v_0 as core::ffi::c_double);
            *((light as *mut BYTE).add(LIGHT_TBL[op as usize].0 as usize) as *mut core::ffi::c_float) = v_0;
        }
        _ => {
            WINE_WARN!("Unknown light parameter %u.\n", op as core::ffi::c_uint);
        }
    }
}
unsafe extern "C" fn d3dx9_set_material_parameter(op: MATERIAL_TYPE, material: *mut D3DMATERIAL9, value: *mut core::ffi::c_void) {
    let material_tbl: [(u32, PCHAR); 5] = [
        (FIELD_OFFSET!(D3DMATERIAL9, Diffuse) as u32, b"MT_DIFFUSE\0".as_ptr() as PCHAR),
        (FIELD_OFFSET!(D3DMATERIAL9, Ambient) as u32, b"MT_AMBIENT\0".as_ptr() as PCHAR),
        (FIELD_OFFSET!(D3DMATERIAL9, Specular) as u32, b"MT_SPECULAR\0".as_ptr() as PCHAR),
        (FIELD_OFFSET!(D3DMATERIAL9, Emissive) as u32, b"MT_EMISSIVE\0".as_ptr() as PCHAR),
        (FIELD_OFFSET!(D3DMATERIAL9, Power) as u32, b"MT_POWER\0".as_ptr() as PCHAR),
    ];

    match (op) as i32 {
        MT_POWER => {
            let v: f32 = *(value as *mut f32);
            if ((*__wine_dbch___default).flags as core::ffi::c_int
                & ((1 as core::ffi::c_int) << (__WINE_DBCL_TRACE as core::ffi::c_int))) != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/effect.c\0".as_ptr() as PCHAR,
                    b"d3dx9_set_material_parameter\0".as_ptr() as PCHAR,
                    1449 as core::ffi::c_int,
                    b"%s %.8e.\n\0".as_ptr() as PCHAR,
                    material_tbl[op as usize].1,
                    v as core::ffi::c_double,
                );
            }
            (*material).Power = v;
        }
        MT_DIFFUSE | MT_AMBIENT | MT_SPECULAR | MT_EMISSIVE => {
            let c: D3DCOLORVALUE = *(value as *mut D3DCOLORVALUE);
            if ((*__wine_dbch___default).flags as core::ffi::c_int
                & ((1 as core::ffi::c_int) << (__WINE_DBCL_TRACE as core::ffi::c_int))) != 0
            {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/directx/wine/d3dx9_36/effect.c\0".as_ptr() as PCHAR,
                    b"d3dx9_set_material_parameter\0".as_ptr() as PCHAR,
                    1460 as core::ffi::c_int,
                    b"%s, value (%.8e %.8e %.8e %.8e).\n\0".as_ptr() as PCHAR,
                    material_tbl[op as usize].1,
                    c.r as core::ffi::c_double,
                    c.g as core::ffi::c_double,
                    c.b as core::ffi::c_double,
                    c.a as core::ffi::c_double,
                );
            }
            *((material as *mut u8).add(material_tbl[op as usize].0 as usize) as *mut D3DCOLORVALUE) = c;
        }
        _ => {
            if ((*__wine_dbch___default).flags as core::ffi::c_int
                & ((1 as core::ffi::c_int) << (__WINE_DBCL_WARN as core::ffi::c_int))) != 0
            {
                let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_1: __wine_debug_class = __WINE_DBCL_WARN;
                ros_dbg_log(
                    __dbcl_1,
                    __dbch_1,
                    b"dll/directx/wine/d3dx9_36/effect.c\0".as_ptr() as PCHAR,
                    b"d3dx9_set_material_parameter\0".as_ptr() as PCHAR,
                    1465 as core::ffi::c_int,
                    b"Unknown material parameter %u.\n\0".as_ptr() as PCHAR,
                    op as core::ffi::c_uint,
                );
            }
        }
    }
}
unsafe extern "C" fn d3dx_set_shader_const_state(
    effect: *mut d3dx_effect,
    op: SHADER_CONSTANT_TYPE,
    index: UINT,
    param: *mut d3dx_parameter,
    value_ptr: *mut ::core::ffi::c_void,
) -> HRESULT {
    struct ConstTblEntry {
        type_: D3DXPARAMETER_TYPE,
        elem_size: UINT,
        name: *const ::core::ffi::c_char,
    }
    const const_tbl: [ConstTblEntry; 6] = [
        ConstTblEntry {
            type_: D3DXPT_FLOAT,
            elem_size: (core::mem::size_of::<f32>() as UINT) * 4,
            name: b"SCT_VSFLOAT\0".as_ptr() as *const ::core::ffi::c_char,
        },
        ConstTblEntry {
            type_: D3DXPT_BOOL,
            elem_size: core::mem::size_of::<BOOL>() as UINT,
            name: b"SCT_VSBOOL\0".as_ptr() as *const ::core::ffi::c_char,
        },
        ConstTblEntry {
            type_: D3DXPT_INT,
            elem_size: (core::mem::size_of::<::core::ffi::c_int>() as UINT) * 4,
            name: b"SCT_VSINT\0".as_ptr() as *const ::core::ffi::c_char,
        },
        ConstTblEntry {
            type_: D3DXPT_FLOAT,
            elem_size: (core::mem::size_of::<f32>() as UINT) * 4,
            name: b"SCT_PSFLOAT\0".as_ptr() as *const ::core::ffi::c_char,
        },
        ConstTblEntry {
            type_: D3DXPT_BOOL,
            elem_size: core::mem::size_of::<BOOL>() as UINT,
            name: b"SCT_PSBOOL\0".as_ptr() as *const ::core::ffi::c_char,
        },
        ConstTblEntry {
            type_: D3DXPT_INT,
            elem_size: (core::mem::size_of::<::core::ffi::c_int>() as UINT) * 4,
            name: b"SCT_PSINT\0".as_ptr() as *const ::core::ffi::c_char,
        },
    ];

    let mut is_heap_buffer: BOOL = (FALSE) as BOOL;
    let mut element_count: UINT;
    let mut buffer: *mut ::core::ffi::c_void = value_ptr;
    let mut value: D3DXVECTOR4 = core::mem::zeroed();
    let mut ret: HRESULT;

    assert!((op as usize) < ARRAY_SIZE!(const_tbl) as usize);
    element_count = (*param).bytes as UINT / const_tbl[op as usize].elem_size;

    if (*param).type_ != const_tbl[op as usize].type_ {
        FIXME!("Unexpected param type %u.\n", (*param).type_);
        return D3DERR_INVALIDCALL;
    }

    if ((*param).bytes as UINT) % const_tbl[op as usize].elem_size != 0 || element_count > 1 {
        let mut param_data_size: UINT;

        if ((*param).bytes as UINT) % const_tbl[op as usize].elem_size != 0 {
            element_count += 1;
        }
        if element_count > 1 {
            WARN!("Setting %u elements.\n", element_count);
            buffer = calloc(element_count as usize, const_tbl[op as usize].elem_size as usize);
            if buffer.is_null() {
                ERR!("Out of memory.\n");
                return E_OUTOFMEMORY;
            }
            is_heap_buffer = (TRUE) as BOOL;
        } else {
            assert!((const_tbl[op as usize].elem_size as usize) <= core::mem::size_of::<D3DXVECTOR4>());
            buffer = core::ptr::addr_of_mut!(value) as *mut ::core::ffi::c_void;
        }
        param_data_size = min!((*param).bytes as UINT, const_tbl[op as usize].elem_size);
        memcpy(buffer, value_ptr, param_data_size as usize);
    }

    match (op as UINT) as i32 {
        SCT_VSFLOAT => {
            ret = SET_D3D_STATE!(effect, SetVertexShaderConstantF, index, buffer as *const FLOAT, element_count);
        }
        SCT_VSBOOL => {
            ret = SET_D3D_STATE!(effect, SetVertexShaderConstantB, index, buffer as *const BOOL, element_count);
        }
        SCT_VSINT => {
            ret = SET_D3D_STATE!(effect, SetVertexShaderConstantI, index, buffer as *const ::core::ffi::c_int, element_count);
        }
        SCT_PSFLOAT => {
            ret = SET_D3D_STATE!(effect, SetPixelShaderConstantF, index, buffer as *const FLOAT, element_count);
        }
        SCT_PSBOOL => {
            ret = SET_D3D_STATE!(effect, SetPixelShaderConstantB, index, buffer as *const BOOL, element_count);
        }
        SCT_PSINT => {
            ret = SET_D3D_STATE!(effect, SetPixelShaderConstantI, index, buffer as *const ::core::ffi::c_int, element_count);
        }
        _ => {
            ret = D3DERR_INVALIDCALL;
        }
    }

    if is_heap_buffer != 0 {
        free(buffer);
    }

    return ret;
}
unsafe extern "C" fn d3dx_set_shader_constants(
    effect: *mut d3dx_effect,
    pass: *mut d3dx_pass,
    param: *mut d3dx_parameter,
    vs: BOOL,
    update_all: BOOL,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut ret: HRESULT;
    let mut params: *mut *mut d3dx_parameter;
    let mut cdesc: *mut D3DXCONSTANT_DESC;
    let mut parameters_count: ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;

    if (*param).param_eval.is_null() {
        FIXME!("param_eval structure is null.\n");
        return D3DERR_INVALIDCALL;
    }
    hr = d3dx_param_eval_set_shader_constants(
        (*effect).manager as *mut ID3DXEffectStateManager,
        (*effect).device,
        (*param).param_eval,
        update_all,
    );
    if hr < 0 {
        return hr;
    }
    params = (*(*param).param_eval).shader_inputs.inputs_param;
    cdesc = (*(*param).param_eval).shader_inputs.inputs;
    parameters_count = (*(*param).param_eval).shader_inputs.input_count;
    ret = D3D_OK;
    i = 0 as ::core::ffi::c_uint;
    while i < parameters_count {
        if !(*params.offset(i as isize)).is_null()
            && (**params.offset(i as isize)).class as ::core::ffi::c_uint
                == D3DXPC_OBJECT as ::core::ffi::c_uint
            && is_param_type_sampler((**params.offset(i as isize)).type_) != 0
        {
            let mut sampler: *mut d3dx_sampler;
            let mut sampler_idx: ::core::ffi::c_uint;

            sampler_idx = 0 as ::core::ffi::c_uint;
            while sampler_idx < (*cdesc.offset(i as isize)).RegisterCount {
                sampler = (if (**params.offset(i as isize)).element_count != 0 {
                    (*(**params.offset(i as isize))
                        .members
                        .offset(sampler_idx as isize))
                    .data
                } else {
                    (**params.offset(i as isize)).data
                }) as *mut d3dx_sampler;

                j = 0 as ::core::ffi::c_uint;
                while j < (*sampler).state_count {
                    hr = d3dx9_apply_state(
                        effect,
                        pass,
                        (*sampler).states.offset(j as isize) as *mut d3dx_state,
                        ((*cdesc.offset(i as isize)).RegisterIndex as ::core::ffi::c_uint)
                            .wrapping_add(sampler_idx)
                            .wrapping_add(
                                (if vs != 0 {
                                    D3DVERTEXTEXTURESAMPLER0
                                } else {
                                    0
                                }) as ::core::ffi::c_uint,
                            ),
                        update_all,
                    );
                    if hr < 0 {
                        ret = hr;
                    }
                    j = j.wrapping_add(1);
                }
                sampler_idx = sampler_idx.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    return ret;
}
unsafe extern "C" fn d3dx9_apply_state(
    effect: *mut d3dx_effect,
    pass: *mut d3dx_pass,
    state: *mut d3dx_state,
    parent_index: UINT,
    update_all: BOOL,
) -> HRESULT {
    let mut param: *mut d3dx_parameter = core::ptr::null_mut();
    let mut param_value: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut param_dirty: BOOL = 0;
    let mut hr: HRESULT = 0;

    hr = d3dx9_get_param_value_ptr(
        pass,
        state,
        &raw mut param_value,
        &raw mut param,
        update_all,
        &raw mut param_dirty,
    );
    if hr < 0 {
        if update_all == 0 && hr == E_FAIL {
            WARN!(
                b"Returning D3D_OK on out of bounds array access.\n\0".as_ptr() as *const core::ffi::c_char,
            );
            return D3D_OK;
        }
        return hr;
    }

    let class: u32 = state_table[(*state).operation as usize].class as u32;
    if !(update_all != 0
        || param_dirty != 0
        || class == (SC_VERTEXSHADER as u32)
        || class == (SC_PIXELSHADER as u32)
        || class == (SC_SETSAMPLER as u32))
    {
        return D3D_OK;
    }

    match (class) as i32 {
        SC_RENDERSTATE => {
            TRACE!(
                b"%s, operation %u, value %lu.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
                state_table[(*state).operation as usize].op,
                *(param_value as *mut DWORD),
            );
            return SET_D3D_STATE!(
                effect,
                SetRenderState,
                state_table[(*state).operation as usize].op,
                *(param_value as *mut DWORD),
            );
        }
        SC_FVF => {
            TRACE!(
                b"%s, value %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
                *(param_value as *mut DWORD),
            );
            return SET_D3D_STATE!(effect, SetFVF, *(param_value as *mut DWORD));
        }
        SC_TEXTURE => {
            let mut unit: UINT = 0;
            unit = if parent_index == !0 {
                (*state).index
            } else {
                parent_index
            };
            return SET_D3D_STATE!(
                effect,
                SetTexture,
                unit,
                *(param_value as *mut *mut IDirect3DBaseTexture9),
            );
        }
        SC_TEXTURESTAGE => {
            TRACE!(
                b"%s, stage %u, value %lu.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
                (*state).index,
                *(param_value as *mut DWORD),
            );
            return SET_D3D_STATE!(
                effect,
                SetTextureStageState,
                (*state).index,
                state_table[(*state).operation as usize].op,
                *(param_value as *mut DWORD),
            );
        }
        SC_SETSAMPLER => {
            let sampler: *mut d3dx_sampler = param_value as *mut d3dx_sampler;
            let mut ret: HRESULT = D3D_OK;
            let mut i: UINT = 0;
            TRACE!(
                b"%s, sampler %u, applying %u states.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
                (*state).index,
                (*sampler).state_count,
            );
            while i < (*sampler).state_count {
                let hr_0: HRESULT = d3dx9_apply_state(
                    effect,
                    pass,
                    (*sampler).states.add(i as usize),
                    (*state).index,
                    update_all,
                );
                if hr_0 < 0 {
                    ret = hr_0;
                }
                i = i.wrapping_add(1);
            }
            return ret;
        }
        SC_SAMPLERSTATE => {
            let sampler: UINT = if parent_index == !0 {
                (*state).index
            } else {
                parent_index
            };
            TRACE!(
                b"%s, sampler %u, value %lu.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
                sampler,
                *(param_value as *mut DWORD),
            );
            return SET_D3D_STATE!(
                effect,
                SetSamplerState,
                sampler,
                state_table[(*state).operation as usize].op,
                *(param_value as *mut DWORD),
            );
        }
        SC_VERTEXSHADER => {
            TRACE!(
                b"%s, shader %p.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
                *(param_value as *mut *mut IDirect3DVertexShader9),
            );
            let set_failed = if update_all != 0 || param_dirty != 0 {
                hr = SET_D3D_STATE!(
                    effect,
                    SetVertexShader,
                    *(param_value as *mut *mut IDirect3DVertexShader9),
                );
                hr < 0
            } else {
                false
            };
            if set_failed {
                ERR!(
                    b"Could not set vertex shader, hr %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
                    hr,
                );
            } else if !(*(param_value as *mut *mut IDirect3DVertexShader9)).is_null() {
                hr = d3dx_set_shader_constants(
                    effect,
                    pass,
                    param,
                    (TRUE) as BOOL,
                    (update_all != 0 || param_dirty != 0) as BOOL,
                );
            }
            return hr;
        }
        SC_PIXELSHADER => {
            TRACE!(
                b"%s, shader %p.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
                *(param_value as *mut *mut IDirect3DPixelShader9),
            );
            let set_failed = if update_all != 0 || param_dirty != 0 {
                hr = SET_D3D_STATE!(
                    effect,
                    SetPixelShader,
                    *(param_value as *mut *mut IDirect3DPixelShader9),
                );
                hr < 0
            } else {
                false
            };
            if set_failed {
                ERR!(
                    b"Could not set pixel shader, hr %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
                    hr,
                );
            } else if !(*(param_value as *mut *mut IDirect3DPixelShader9)).is_null() {
                hr = d3dx_set_shader_constants(
                    effect,
                    pass,
                    param,
                    (FALSE) as BOOL,
                    (update_all != 0 || param_dirty != 0) as BOOL,
                );
            }
            return hr;
        }
        SC_TRANSFORM => {
            TRACE!(
                b"%s, state %u.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
                (*state).index,
            );
            return SET_D3D_STATE!(
                effect,
                SetTransform,
                state_table[(*state).operation as usize].op + (*state).index,
                param_value as *mut D3DMATRIX,
            );
        }
        SC_LIGHTENABLE => {
            TRACE!(
                b"%s, index %u, value %u.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
                (*state).index,
                *(param_value as *mut BOOL),
            );
            return SET_D3D_STATE!(
                effect,
                LightEnable,
                (*state).index,
                *(param_value as *mut BOOL),
            );
        }
        SC_LIGHT => {
            TRACE!(
                b"%s, index %u, op %u.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
                (*state).index,
                state_table[(*state).operation as usize].op,
            );
            d3dx9_set_light_parameter(
                state_table[(*state).operation as usize].op as LIGHT_TYPE,
                &raw mut (*effect).current_light[(*state).index as usize],
                param_value,
            );
            (*effect).light_updated |= 1 << (*state).index;
            return D3D_OK;
        }
        SC_MATERIAL => {
            TRACE!(
                b"%s, index %u, op %u.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
                (*state).index,
                state_table[(*state).operation as usize].op,
            );
            d3dx9_set_material_parameter(
                state_table[(*state).operation as usize].op as MATERIAL_TYPE,
                &raw mut (*effect).current_material,
                param_value,
            );
            (*effect).material_updated = (TRUE as i32);
            return D3D_OK;
        }
        SC_NPATCHMODE => {
            TRACE!(
                b"%s, nsegments %f.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
                *(param_value as *mut f32) as f64,
            );
            return SET_D3D_STATE!(effect, SetNPatchMode, *(param_value as *mut f32));
        }
        SC_SHADERCONST => {
            TRACE!(
                b"%s, index %u, op %u.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
                (*state).index,
                state_table[(*state).operation as usize].op,
            );
            return d3dx_set_shader_const_state(
                effect,
                state_table[(*state).operation as usize].op as SHADER_CONSTANT_TYPE,
                (*state).index,
                param,
                param_value,
            );
        }
        _ => {
            FIXME!(
                b"%s not handled.\n\0".as_ptr() as *const core::ffi::c_char,
                state_table[(*state).operation as usize].name,
            );
        }
    }
    return D3D_OK;
}
unsafe extern "C" fn d3dx9_apply_pass_states(effect: *mut d3dx_effect, pass: *mut d3dx_pass, update_all: BOOL) -> HRESULT {
    let mut i: UINT;
    let mut ret: HRESULT;
    let mut hr: HRESULT;
    let new_update_version: ULONG64 = next_effect_update_version(effect);

    ret = D3D_OK;
    i = 0;
    while i < (*pass).state_count {
        hr = d3dx9_apply_state(
            effect,
            pass,
            &raw mut (*(*pass).states.add(i as usize)),
            !0,
            update_all,
        );
        if hr < 0 {
            WARN!(b"Error applying state, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
            ret = hr;
        }
        i = i.wrapping_add(1);
    }

    if (*effect).light_updated != 0 {
        i = 0;
        while (i as usize) < (ARRAY_SIZE!((*effect).current_light) as usize) {
            if ((*effect).light_updated & (1 << i)) != 0
                && {
                    hr = SET_D3D_STATE!(effect, SetLight, i, &raw mut (*effect).current_light[i as usize]);
                    hr < 0
                }
            {
                WARN!(b"Error setting light, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
                ret = hr;
            }
            i = i.wrapping_add(1);
        }
        (*effect).light_updated = 0;
    }

    if (*effect).material_updated != 0
        && {
            hr = SET_D3D_STATE!(effect, SetMaterial, &raw mut (*effect).current_material);
            hr < 0
        }
    {
        WARN!(b"Error setting material, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        ret = hr;
    }
    (*effect).material_updated = (FALSE as i32);

    (*pass).update_version = new_update_version;
    ret
}
unsafe extern "C" fn param_set_data_pointer(param: *mut d3dx_parameter, data: *mut u8, child: BOOL, free_data: BOOL) {
    let mut member_data: *mut u8 = data;
    let mut i: u32;
    let count: u32 = if (*param).element_count != 0 {
        (*param).element_count
    } else {
        (*param).member_count
    };
    i = 0;
    while i < count {
        param_set_data_pointer((*param).members.add(i as usize), member_data, (TRUE) as BOOL, free_data);
        if !data.is_null() {
            member_data = member_data.add((*(*param).members.add(i as usize)).bytes as usize);
        }
        i = i.wrapping_add(1);
    }
    if free_data != 0 {
        free_parameter_data(param, child);
    }
    (*param).data = data as *mut core::ffi::c_void;
}
unsafe extern "C" fn is_same_parameter(param1_: *mut ::core::ffi::c_void, param2: *mut d3dx_parameter) -> BOOL {
    let param1: *mut d3dx_parameter = param1_ as *mut d3dx_parameter;
    let mut matches: BOOL;
    let mut i: ::core::ffi::c_uint;
    let mut member_count: ::core::ffi::c_uint;

    matches = ((strcmp((*param1).name, (*param2).name) == 0)
        && ((*param1).class as ::core::ffi::c_uint == (*param2).class as ::core::ffi::c_uint)
        && ((*param1).type_ as ::core::ffi::c_uint == (*param2).type_ as ::core::ffi::c_uint)
        && ((*param1).rows == (*param2).rows)
        && ((*param1).columns == (*param2).columns)
        && ((*param1).element_count == (*param2).element_count)
        && ((*param1).member_count == (*param2).member_count)) as ::core::ffi::c_int as BOOL;

    member_count = if (*param1).element_count != 0 {
        (*param1).element_count
    } else {
        (*param1).member_count
    };

    if matches == 0 || member_count == 0 {
        return matches;
    }

    i = 0;
    while i < member_count {
        if is_same_parameter(
            (*param1).members.add(i as usize) as *mut ::core::ffi::c_void,
            (*param2).members.add(i as usize),
        ) == 0
        {
            return (FALSE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    return (TRUE) as BOOL;
}
unsafe extern "C" fn d3dx_pool_sync_shared_parameter(pool: *mut d3dx_effect_pool, param: *mut d3dx_top_level_parameter) -> HRESULT {
    let mut i: ::core::ffi::c_uint = 0;
    let mut free_entry_index: ::core::ffi::c_uint = 0;
    let mut new_size: ::core::ffi::c_uint = 0;
    let mut new_count: ::core::ffi::c_uint = 0;

    if ((*param).param.flags & PARAMETER_FLAG_SHARED) == 0 || pool.is_null() || is_param_type_sampler((*param).param.type_) != 0 {
        return D3D_OK;
    }

    free_entry_index = (*pool).size;
    i = 0;
    while i < (*pool).size {
        if (*(*pool).shared_data.add(i as usize)).count == 0 {
            free_entry_index = i;
        } else if is_same_parameter(
            core::ptr::addr_of_mut!((*param).param) as *mut ::core::ffi::c_void,
            core::ptr::addr_of_mut!((**(*(*pool).shared_data.add(i as usize)).parameters.add(0 as usize)).param),
        ) != 0 {
            break;
        }
        i = i.wrapping_add(1);
    }

    'oom: {
        if i == (*pool).size {
            i = free_entry_index;
            if i == (*pool).size {
                let mut new_alloc: *mut d3dx_shared_data = core::ptr::null_mut();

                if (*pool).size == 0 {
                    new_size = INITIAL_POOL_SIZE;
                    new_alloc = calloc(
                        new_size as size_t,
                        core::mem::size_of::<d3dx_shared_data>() as size_t,
                    ) as *mut d3dx_shared_data;
                    if new_alloc.is_null() {
                        break 'oom;
                    }
                } else {
                    new_size = (*pool).size.wrapping_mul(2);
                    new_alloc = _recalloc(
                        (*pool).shared_data as *mut ::core::ffi::c_void,
                        new_size as size_t,
                        core::mem::size_of::<d3dx_shared_data>() as size_t,
                    ) as *mut d3dx_shared_data;
                    if new_alloc.is_null() {
                        break 'oom;
                    }
                    if new_alloc != (*pool).shared_data {
                        let mut j: ::core::ffi::c_uint = 0;
                        let mut k: ::core::ffi::c_uint = 0;
                        j = 0;
                        while j < (*pool).size {
                            k = 0;
                            while k < (*new_alloc.add(j as usize)).count {
                                (*(*(*new_alloc.add(j as usize)).parameters.add(k as usize))).shared_data =
                                    new_alloc.add(j as usize);
                                k = k.wrapping_add(1);
                            }
                            j = j.wrapping_add(1);
                        }
                    }
                }
                (*pool).shared_data = new_alloc;
                (*pool).size = new_size;
            }
            (*(*pool).shared_data.add(i as usize)).data = (*param).param.data;
        } else {
            param_set_data_pointer(
                core::ptr::addr_of_mut!((*param).param),
                (*(*pool).shared_data.add(i as usize)).data as *mut u8,
                (FALSE) as BOOL,
                (TRUE) as BOOL,
            );
        }

        (*(*pool).shared_data.add(i as usize)).count = (*(*pool).shared_data.add(i as usize)).count.wrapping_add(1);
        new_count = (*(*pool).shared_data.add(i as usize)).count;
        if new_count >= (*(*pool).shared_data.add(i as usize)).size {
            let mut new_alloc_0: *mut *mut d3dx_top_level_parameter = core::ptr::null_mut();

            new_size = if (*(*pool).shared_data.add(i as usize)).size != 0 {
                (*(*pool).shared_data.add(i as usize)).size.wrapping_mul(2)
            } else {
                INITIAL_SHARED_DATA_SIZE
            };
            new_alloc_0 = _recalloc(
                (*(*pool).shared_data.add(i as usize)).parameters as *mut ::core::ffi::c_void,
                new_size as size_t,
                core::mem::size_of::<*mut d3dx_top_level_parameter>() as size_t,
            ) as *mut *mut d3dx_top_level_parameter;
            if new_alloc_0.is_null() {
                break 'oom;
            }
            (*(*pool).shared_data.add(i as usize)).parameters = new_alloc_0;
            (*(*pool).shared_data.add(i as usize)).size = new_size;
        }

        (*param).shared_data = (*pool).shared_data.add(i as usize);
        *(*(*pool).shared_data.add(i as usize))
            .parameters
            .add(new_count.wrapping_sub(1) as usize) = param;

        return D3D_OK;
    }

    ERR!(b"Out of memory.\n\0".as_ptr() as PCHAR);
    return E_OUTOFMEMORY;
}
unsafe extern "C" fn param_zero_data_func(dummy: *mut core::ffi::c_void, param: *mut d3dx_parameter) -> BOOL {
    (*param).data = core::ptr::null_mut();
    return (FALSE) as BOOL;
}
unsafe extern "C" fn d3dx_pool_release_shared_parameter(param: *mut d3dx_top_level_parameter) {
    let mut new_count: core::ffi::c_uint;

    if ((*param).param.flags & (PARAMETER_FLAG_SHARED as uint32_t)) == 0 || (*param).shared_data.is_null() {
        return;
    }
    (*(*param).shared_data).count = (*(*param).shared_data).count.wrapping_sub(1);
    new_count = (*(*param).shared_data).count;

    if new_count != 0 {
        let mut i: core::ffi::c_uint = 0 as core::ffi::c_uint;
        while i < new_count {
            if *(*(*param).shared_data).parameters.offset(i as isize) == param {
                memmove(
                    (*(*param).shared_data).parameters.offset(i as isize) as *mut core::ffi::c_void,
                    (*(*param).shared_data)
                        .parameters
                        .offset(i.wrapping_add(1 as core::ffi::c_uint) as isize)
                        as *const core::ffi::c_void,
                    (core::mem::size_of::<*mut d3dx_top_level_parameter>() as size_t)
                        .wrapping_mul(new_count.wrapping_sub(i) as size_t),
                );
                break;
            } else {
                i = i.wrapping_add(1);
            }
        }
        walk_parameter_tree(
            core::ptr::addr_of_mut!((*param).param),
            Some(param_zero_data_func),
            core::ptr::null_mut(),
        );
    } else {
        free((*(*param).shared_data).parameters as *mut core::ffi::c_void);
        (*(*param).shared_data).parameters = core::ptr::null_mut();
        (*(*param).shared_data).size = 0 as core::ffi::c_uint;
        (*param).shared_data = core::ptr::null_mut();
    }
}
unsafe extern "C" fn impl_from_ID3DXEffectPool(iface: *mut ID3DXEffectPool) -> *mut d3dx_effect_pool {
    (iface as usize).wrapping_sub(
        core::mem::offset_of!(d3dx_effect_pool, ID3DXEffectPool_iface)
            as usize,
    ) as *mut d3dx_effect_pool
}
unsafe extern "C" fn impl_from_ID3DXEffect(iface: *mut ID3DXEffect) -> *mut d3dx_effect {
    (iface as usize).wrapping_sub(
        core::mem::offset_of!(d3dx_effect, ID3DXEffect_iface) as usize,
    ) as *mut d3dx_effect
}

unsafe extern "system" fn d3dx_effect_QueryInterface(iface: *mut ID3DXEffect, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_ID3DXEffect)) != false
    {
        (*(*iface).lpVtbl).AddRef.unwrap_unchecked()(iface);
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    ERR!(b"Interface %s not found\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    return E_NOINTERFACE;
}
unsafe extern "system" fn d3dx_effect_AddRef(iface: *mut ID3DXEffect) -> ULONG {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*effect).ref_) as *mut core::ffi::c_long) as ULONG;
    TRACE!("%p increasing refcount to %lu.\n", effect, refcount);

    refcount
}
unsafe extern "system" fn d3dx_effect_Release(iface: *mut ID3DXEffect) -> ULONG {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*effect).ref_)) as ULONG;
    TRACE!("%p decreasing refcount to %lu.\n", effect, refcount);

    if refcount == 0 {
        d3dx_effect_cleanup(effect);
    }

    return refcount;
}

unsafe extern "system" fn d3dx_effect_GetDesc(iface: *mut ID3DXEffect, desc: *mut D3DXEFFECT_DESC) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);

    if desc.is_null() {
        WARN!(b"Invalid argument specified.\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    (*desc).Creator = b"D3DX Effect Compiler\0".as_ptr() as PCHAR;
    (*desc).Functions = 0 as UINT;
    (*desc).Parameters = (*effect).params.count as UINT;
    (*desc).Techniques = (*effect).technique_count as UINT;

    D3D_OK
}

unsafe extern "system" fn d3dx_effect_GetParameterDesc(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, desc: *mut D3DXPARAMETER_DESC) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if desc.is_null() || param.is_null() {
        WARN!(b"Invalid argument specified.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return D3DERR_INVALIDCALL;
    }

    (*desc).Name = (*param).name;
    (*desc).Semantic = (*param).semantic;
    (*desc).Class = (*param).class;
    (*desc).Type = (*param).type_;
    (*desc).Rows = (*param).rows as UINT;
    (*desc).Columns = (*param).columns as UINT;
    (*desc).Elements = (*param).element_count as UINT;
    (*desc).Annotations = (if is_top_level_parameter(param) != 0 {
        (*top_level_parameter_from_parameter(param)).annotation_count
    } else {
        0
    }) as UINT;
    (*desc).StructMembers = (*param).member_count as UINT;
    (*desc).Flags = (*param).flags as DWORD;
    (*desc).Bytes = (*param).bytes as UINT;

    return D3D_OK;
}

unsafe extern "system" fn d3dx_effect_GetTechniqueDesc(iface: *mut ID3DXEffect, technique: D3DXHANDLE, desc: *mut D3DXTECHNIQUE_DESC) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let tech: *mut d3dx_technique = if !technique.is_null() {
        get_valid_technique(effect, technique)
    } else {
        (*effect).techniques.add(0 as usize)
    };

    if desc.is_null() || tech.is_null() {
        WARN!("Invalid argument specified.\n");
        return D3DERR_INVALIDCALL;
    }

    (*desc).Name = (*tech).name;
    (*desc).Passes = (*tech).pass_count as UINT;
    (*desc).Annotations = (*tech).annotation_count as UINT;

    return D3D_OK;
}

unsafe extern "system" fn d3dx_effect_GetPassDesc(iface: *mut ID3DXEffect, pass_handle: D3DXHANDLE, desc: *mut D3DXPASS_DESC) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let pass: *mut d3dx_pass = get_valid_pass(effect, pass_handle);
    let mut i: ::core::ffi::c_uint;

    if desc.is_null() || pass.is_null() {
        WARN!(b"Invalid argument specified.\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    (*desc).Name = (*pass).name;
    (*desc).Annotations = (*pass).annotation_count;

    (*desc).pVertexShaderFunction = core::ptr::null_mut();
    (*desc).pPixelShaderFunction = core::ptr::null_mut();

    if (*effect).flags & D3DXFX_NOT_CLONEABLE != 0 {
        return D3D_OK;
    }

    i = 0;
    while i < (*pass).state_count {
        let state: *mut d3dx_state = (*pass).states.offset(i as isize);

        if state_table[(*state).operation as usize].class as u32 == SC_VERTEXSHADER as u32
            || state_table[(*state).operation as usize].class as u32 == SC_PIXELSHADER as u32
        {
            let mut param: *mut d3dx_parameter = core::ptr::null_mut();
            let mut param_value: *mut ::core::ffi::c_void = core::ptr::null_mut();
            let mut param_dirty: BOOL = 0;
            let mut hr: HRESULT;
            let data: *mut ::core::ffi::c_void;

            hr = d3dx9_get_param_value_ptr(
                pass,
                (*pass).states.offset(i as isize),
                &raw mut param_value,
                &raw mut param,
                (FALSE) as BOOL,
                &raw mut param_dirty,
            );
            if hr < 0 {
                return hr;
            }

            data = if (*param).object_id != 0 {
                (*(*effect).objects.offset((*param).object_id as isize)).data
            } else {
                core::ptr::null_mut()
            };
            if state_table[(*state).operation as usize].class as u32 == SC_VERTEXSHADER as u32 {
                (*desc).pVertexShaderFunction = data as *const DWORD;
            } else {
                (*desc).pPixelShaderFunction = data as *const DWORD;
            }
        }
        i = i.wrapping_add(1);
    }

    D3D_OK
}
unsafe extern "system" fn d3dx_effect_GetFunctionDesc(
    iface: *mut ID3DXEffect,
    shader: D3DXHANDLE,
    desc: *mut D3DXFUNCTION_DESC,
) -> HRESULT {
    FIXME!("iface %p, shader %p, desc %p stub.\n", iface, shader, desc);
    E_NOTIMPL
}
unsafe extern "system" fn d3dx_effect_GetParameter(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, index: UINT) -> D3DXHANDLE {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if parameter.is_null() {
        if index < (*effect).params.count {
            return get_parameter_handle(core::ptr::addr_of_mut!((*(*effect).params.parameters.add(index as usize)).param));
        }
    } else {
        if !param.is_null() && (*param).element_count == 0 && index < (*param).member_count {
            return get_parameter_handle((*param).members.add(index as usize));
        }
    }

    WARN!("Parameter not found.\n");

    core::ptr::null_mut()
}

unsafe extern "system" fn d3dx_effect_GetParameterByName(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, name: *const core::ffi::c_char) -> D3DXHANDLE {
    TRACE!("iface %p, parameter %p, name %s.\n", iface, parameter, debugstr_a(name));
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);
    let handle: D3DXHANDLE;

    if name.is_null() {
        handle = get_parameter_handle(param);
        return handle;
    }

    handle = get_parameter_handle(get_parameter_by_name(core::ptr::addr_of_mut!((*effect).params), param, name));

    handle
}

unsafe extern "system" fn d3dx_effect_GetParameterBySemantic(
    iface: *mut ID3DXEffect,
    parameter: D3DXHANDLE,
    semantic: *const core::ffi::c_char,
) -> D3DXHANDLE {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);
    let mut temp_param: *mut d3dx_parameter;
    let mut i: core::ffi::c_uint;

    if parameter.is_null() {
        i = 0 as core::ffi::c_uint;
        while i < (*effect).params.count {
            temp_param = core::ptr::addr_of_mut!((*(*effect).params.parameters.offset(i as isize)).param);

            if (*temp_param).semantic.is_null() {
                if semantic.is_null() {
                    TRACE!("Returning parameter %p\n", temp_param);
                    return get_parameter_handle(temp_param);
                }
            } else if stricmp((*temp_param).semantic, semantic) == 0 {
                TRACE!("Returning parameter %p\n", temp_param);
                return get_parameter_handle(temp_param);
            }
            i = i.wrapping_add(1);
        }
    } else if !param.is_null() {
        i = 0 as core::ffi::c_uint;
        while i < (*param).member_count {
            temp_param = (*param).members.offset(i as isize) as *mut d3dx_parameter;

            if (*temp_param).semantic.is_null() {
                if semantic.is_null() {
                    TRACE!("Returning parameter %p\n", temp_param);
                    return get_parameter_handle(temp_param);
                }
            } else if stricmp((*temp_param).semantic, semantic) == 0 {
                TRACE!("Returning parameter %p\n", temp_param);
                return get_parameter_handle(temp_param);
            }
            i = i.wrapping_add(1);
        }
    }

    WARN!("Parameter not found.\n");

    core::ptr::null_mut()
}

unsafe extern "system" fn d3dx_effect_GetParameterElement(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, index: UINT) -> D3DXHANDLE {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if param.is_null() {
        if index < (*effect).params.count {
            return get_parameter_handle(core::ptr::addr_of_mut!(
                (*(*effect).params.parameters.offset(index as isize)).param
            ));
        }
    } else {
        if index < (*param).element_count {
            return get_parameter_handle((*param).members.offset(index as isize));
        }
    }

    WARN!("Parameter not found.\n");

    core::ptr::null_mut()
}

unsafe extern "system" fn d3dx_effect_GetTechnique(iface: *mut ID3DXEffect, index: UINT) -> D3DXHANDLE {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);

    if index >= (*effect).technique_count {
        WARN!("Invalid argument specified.\n");
        return core::ptr::null_mut();
    }

    return get_technique_handle((*effect).techniques.add(index as usize));
}

unsafe extern "system" fn d3dx_effect_GetTechniqueByName(iface: *mut ID3DXEffect, name: *const core::ffi::c_char) -> D3DXHANDLE {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let tech: *mut d3dx_technique = get_technique_by_name(effect, name);

    if !tech.is_null() {
        let t: D3DXHANDLE = get_technique_handle(tech);
        return t;
    }

    WARN!(b"Technique not found.\n\0".as_ptr() as *const core::ffi::c_char);

    core::ptr::null_mut()
}

unsafe extern "system" fn d3dx_effect_GetPass(iface: *mut ID3DXEffect, technique: D3DXHANDLE, index: UINT) -> D3DXHANDLE {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let tech: *mut d3dx_technique = get_valid_technique(effect, technique);

    if !tech.is_null() && index < (*tech).pass_count {
        return get_pass_handle((*tech).passes.add(index as usize));
    }

    WARN!(b"Pass not found.\n\0".as_ptr() as PCHAR);

    core::ptr::null_mut()
}

unsafe extern "system" fn d3dx_effect_GetPassByName(iface: *mut ID3DXEffect, technique: D3DXHANDLE, name: *const core::ffi::c_char) -> D3DXHANDLE {
    let effect = impl_from_ID3DXEffect(iface);
    let tech = get_valid_technique(effect, technique);

    if !tech.is_null() && !name.is_null() {
        let mut i: u32 = 0;

        while i < (*tech).pass_count {
            let pass: *mut d3dx_pass = (*tech).passes.offset(i as isize);

            if strcmp((*pass).name, name) == 0 {
                TRACE!("Returning pass %p\n", pass);
                return get_pass_handle(pass);
            }
            i = i.wrapping_add(1);
        }
    }

    WARN!(b"Pass not found.\n\0".as_ptr() as PCHAR);

    core::ptr::null_mut()
}
unsafe extern "system" fn d3dx_effect_GetFunction(
    iface: *mut ID3DXEffect,
    index: UINT,
) -> D3DXHANDLE {
    FIXME!("iface %p, index %u stub.\n", iface, index);
    (NULL).cast_const().cast()
}
unsafe extern "system" fn d3dx_effect_GetFunctionByName(
    iface: *mut ID3DXEffect,
    name: *const i8,
) -> D3DXHANDLE {
    FIXME!("iface %p, name %s stub.\n", iface, debugstr_a(name));
    (NULL).cast_const().cast()
}

unsafe extern "system" fn d3dx_effect_GetAnnotation(iface: *mut ID3DXEffect, object: D3DXHANDLE, index: UINT) -> D3DXHANDLE {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let mut annotations: *mut d3dx_parameter = core::ptr::null_mut();
    let annotation_count: core::ffi::c_uint;

    annotation_count = get_annotation_from_object(effect, object, core::ptr::addr_of_mut!(annotations));

    if index < annotation_count {
        return get_parameter_handle(annotations.add(index as usize));
    }

    WARN!(b"Annotation not found.\n\0".as_ptr() as PCHAR);

    core::ptr::null_mut()
}

unsafe extern "system" fn d3dx_effect_GetAnnotationByName(iface: *mut ID3DXEffect, object: D3DXHANDLE, name: *const core::ffi::c_char) -> D3DXHANDLE {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let mut annotation: *mut d3dx_parameter = core::ptr::null_mut();
    let mut annotations: *mut d3dx_parameter = core::ptr::null_mut();
    let mut annotation_count: u32;

    if name.is_null() {
        WARN!("Invalid argument specified\n");
        return core::ptr::null_mut();
    }

    annotation_count = get_annotation_from_object(effect, object, &mut annotations);

    annotation = get_annotation_by_name(effect, annotation_count, annotations, name);
    if !annotation.is_null() {
        TRACE!("Returning parameter %p\n", annotation);
        return get_parameter_handle(annotation);
    }

    WARN!("Annotation not found.\n");

    core::ptr::null_mut()
}

unsafe extern "system" fn d3dx_effect_SetValue(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, data: *const core::ffi::c_void, bytes: UINT) -> HRESULT {
    let effect = impl_from_ID3DXEffect(iface);
    let param = get_valid_parameter(effect, parameter);
    if param.is_null() {
        WARN!("Invalid parameter %p specified.\n", parameter);
        return D3DERR_INVALIDCALL;
    }
    if (*param).class == D3DXPC_OBJECT && is_param_type_sampler((*param).type_) != 0 {
        WARN!("Parameter is a sampler, returning E_FAIL.\n");
        return E_FAIL;
    }
    if !data.is_null() && (*param).bytes <= bytes {
        return set_value(param, data, bytes, param_get_data_and_dirtify(effect, param, (*param).bytes, (TRUE) as BOOL));
    }
    WARN!("Invalid argument specified.\n");
    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_GetValue(
    iface: *mut ID3DXEffect,
    parameter: D3DXHANDLE,
    data: *mut core::ffi::c_void,
    bytes: UINT,
) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);
    let mut i: UINT = 0;

    if param.is_null() {
        WARN!(b"Invalid parameter %p specified.\n\0".as_ptr() as PCHAR, parameter);
        return D3DERR_INVALIDCALL;
    }
    if (*param).class == D3DXPC_OBJECT && is_param_type_sampler((*param).type_) != 0 {
        WARN!(b"Parameter is a sampler, returning E_FAIL.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    if !data.is_null() && (*param).bytes <= bytes {
        match (*param).type_ {
            D3DXPT_VOID
            | D3DXPT_INT
            | D3DXPT_FLOAT
            | D3DXPT_STRING => {}

            D3DXPT_BOOL => {
                let src: *mut BOOL = (*param).data as *mut BOOL;
                let dst: *mut BOOL = data as *mut BOOL;

                i = 0;
                while (i as usize) < ((*param).bytes as usize) / core::mem::size_of::<BOOL>() {
                    *dst.offset(i as isize) = (*src.offset(i as isize) != 0) as BOOL;
                    i = i.wrapping_add(1);
                }

                return D3D_OK;
            }

            D3DXPT_VERTEXSHADER
            | D3DXPT_PIXELSHADER
            | D3DXPT_TEXTURE
            | D3DXPT_TEXTURE1D
            | D3DXPT_TEXTURE2D
            | D3DXPT_TEXTURE3D
            | D3DXPT_TEXTURECUBE => {
                i = 0;
                let limit: UINT = if (*param).element_count != 0 {
                    (*param).element_count
                } else {
                    1
                };
                while i < limit {
                    let unk: *mut IUnknown = *((*param).data as *mut *mut IUnknown).offset(i as isize);
                    if !unk.is_null() {
                        IUnknown_AddRef(unk);
                    }
                    i = i.wrapping_add(1);
                }
            }

            _ => {
                FIXME!(
                    b"Unhandled type %s.\n\0".as_ptr() as PCHAR,
                    debug_d3dxparameter_type((*param).type_),
                );
            }
        }

        memcpy(data, (*param).data, (*param).bytes as usize);
        return D3D_OK;
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_SetBool(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, mut b: BOOL) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !param.is_null() && (*param).element_count == 0 && (*param).rows == 1 && (*param).columns == 1
    {
        set_number(
            param_get_data_and_dirtify(effect, param, core::mem::size_of::<core::ffi::c_int>() as core::ffi::c_uint, (TRUE) as BOOL),
            (*param).type_,
            core::ptr::addr_of_mut!(b) as *const core::ffi::c_void,
            D3DXPT_BOOL,
        );
        return D3D_OK;
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_GetBool(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, b: *mut BOOL) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !b.is_null() && !param.is_null() && (*param).element_count == 0 && (*param).rows == 1 && (*param).columns == 1
    {
        set_number(b as *mut core::ffi::c_void, D3DXPT_BOOL, (*param).data, (*param).type_);
        return D3D_OK;
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_SetBoolArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, b: *const BOOL, count: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);
    let mut data: *mut DWORD;

    if !param.is_null() {
        let mut i: core::ffi::c_uint;
        let size: core::ffi::c_uint = min!(count as usize, ((*param).bytes as usize) / core::mem::size_of::<DWORD>()) as core::ffi::c_uint;

        match (*param).class as core::ffi::c_uint {
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_MATRIX_ROWS => {
                data = param_get_data_and_dirtify(
                    effect,
                    param,
                    (size as usize).wrapping_mul(core::mem::size_of::<core::ffi::c_int>()) as core::ffi::c_uint,
                    (TRUE) as BOOL,
                ) as *mut DWORD;
                i = 0 as core::ffi::c_uint;
                while i < size {
                    /* don't crop the input, use D3DXPT_INT instead of D3DXPT_BOOL */
                    set_number(
                        data.offset(i as isize) as *mut core::ffi::c_void,
                        (*param).type_,
                        b.offset(i as isize) as *const BOOL as *const core::ffi::c_void,
                        D3DXPT_INT,
                    );
                    i = i.wrapping_add(1);
                }
                return D3D_OK;
            }
            D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!("Unhandled class %s.\n", debug_d3dxparameter_class((*param).class));
            }
        }
    }

    WARN!("Parameter not found.\n");

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_GetBoolArray(
    iface: *mut ID3DXEffect,
    parameter: D3DXHANDLE,
    b: *mut BOOL,
    count: UINT,
) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);
    WINE_TRACE!("iface %p, parameter %p, b %p, count %u.\n", iface, parameter, b, count);
    if !b.is_null()
        && !param.is_null()
        && ((*param).class as ::core::ffi::c_uint
            == D3DXPC_SCALAR as ::core::ffi::c_uint
            || (*param).class as ::core::ffi::c_uint
                == D3DXPC_VECTOR as ::core::ffi::c_uint
            || (*param).class as ::core::ffi::c_uint
                == D3DXPC_MATRIX_ROWS as ::core::ffi::c_uint
            || (*param).class as ::core::ffi::c_uint
                == D3DXPC_MATRIX_COLUMNS as ::core::ffi::c_uint)
    {
        let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        let size: ::core::ffi::c_uint = min!(
            count as usize,
            (*param).bytes as usize / core::mem::size_of::<DWORD>(),
        ) as ::core::ffi::c_uint;
        while i < size {
            set_number(
                b.add(i as usize) as *mut ::core::ffi::c_void,
                D3DXPT_BOOL,
                ((*param).data as *mut DWORD).add(i as usize) as *const ::core::ffi::c_void,
                (*param).type_,
            );
            i = i.wrapping_add(1);
        }
        return D3D_OK;
    }
    WINE_WARN!("Parameter not found.\n");
    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_SetInt(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, mut n: INT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !param.is_null() && (*param).element_count == 0 {
        if (*param).rows == 1 as core::ffi::c_uint
            && (*param).columns == 1 as core::ffi::c_uint
        {
            let mut value: DWORD = 0;
            set_number(
                &raw mut value as *mut core::ffi::c_void,
                (*param).type_ as core::ffi::c_uint as _,
                &raw mut n as *const core::ffi::c_void,
                D3DXPT_INT as _,
            );
            *(param_get_data_and_dirtify(
                effect,
                param,
                core::mem::size_of::<core::ffi::c_int>() as core::ffi::c_uint,
                (value != *((*param).data as *mut DWORD)) as BOOL,
            ) as *mut DWORD) = value;
            return D3D_OK as HRESULT;
        }

        if (*param).type_ as core::ffi::c_uint == D3DXPT_FLOAT as core::ffi::c_uint
            && (((*param).class as core::ffi::c_uint == D3DXPC_VECTOR as core::ffi::c_uint
                && (*param).columns != 2 as core::ffi::c_uint)
                || ((*param).class as core::ffi::c_uint == D3DXPC_MATRIX_ROWS as core::ffi::c_uint
                    && (*param).rows != 2 as core::ffi::c_uint
                    && (*param).columns == 1 as core::ffi::c_uint))
        {
            let data: *mut f32;

            data = param_get_data_and_dirtify(
                effect,
                param,
                ((min!(
                    4 as core::ffi::c_uint,
                    (*param).rows.wrapping_mul((*param).columns),
                )) as usize)
                    .wrapping_mul(core::mem::size_of::<f32>() as usize) as core::ffi::c_uint,
                TRUE as BOOL,
            ) as *mut f32;

            *data.offset(0 as isize) =
                (((n & 0xff0000 as INT) >> 16 as INT) as f32)
                    * INT_FLOAT_MULTI_INVERSE as f32;
            *data.offset(1 as isize) =
                (((n & 0xff00 as INT) >> 8 as INT) as f32)
                    * INT_FLOAT_MULTI_INVERSE as f32;
            *data.offset(2 as isize) =
                ((n & 0xff as INT) as f32) * INT_FLOAT_MULTI_INVERSE as f32;
            if (*param).rows.wrapping_mul((*param).columns) > 3 as core::ffi::c_uint {
                *data.offset(3 as isize) =
                    ((((n as core::ffi::c_uint) & 0xff000000 as core::ffi::c_uint)
                        >> 24 as core::ffi::c_uint) as f32)
                        * INT_FLOAT_MULTI_INVERSE as f32;
            }

            return D3D_OK as HRESULT;
        }
    }

    WINE_WARN!("Parameter not found.\n");

    return D3DERR_INVALIDCALL as HRESULT;
}

unsafe extern "system" fn d3dx_effect_GetInt(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, n: *mut INT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !n.is_null() && !param.is_null() && (*param).element_count == 0 {
        if (*param).columns == 1 && (*param).rows == 1 {
            set_number(
                n as *mut core::ffi::c_void,
                D3DXPT_INT,
                (*param).data,
                (*param).type_,
            );
            return D3D_OK;
        }

        if (*param).type_ == D3DXPT_FLOAT
            && (((*param).class == D3DXPC_VECTOR && (*param).columns != 2)
                || ((*param).class == D3DXPC_MATRIX_ROWS
                    && (*param).rows != 2
                    && (*param).columns == 1))
        {
            *n = (min!(
                max!(0.0f32, *((*param).data as *mut f32).offset(2)),
                1.0f32,
            ) * INT_FLOAT_MULTI) as INT;
            *n += ((min!(
                max!(0.0f32, *((*param).data as *mut f32).offset(1)),
                1.0f32,
            ) * INT_FLOAT_MULTI) as INT)
                << 8;
            *n += ((min!(
                max!(0.0f32, *((*param).data as *mut f32).offset(0)),
                1.0f32,
            ) * INT_FLOAT_MULTI) as INT)
                << 16;
            if (*param).columns.wrapping_mul((*param).rows) > 3 {
                *n += ((min!(
                    max!(0.0f32, *((*param).data as *mut f32).offset(3)),
                    1.0f32,
                ) * INT_FLOAT_MULTI) as INT)
                    << 24;
            }

            return D3D_OK;
        }
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_SetIntArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, n: *const INT, count: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);
    let data: *mut DWORD;

    if !param.is_null() {
        let mut i: core::ffi::c_uint;
        let size: core::ffi::c_uint = min!(count, (*param).bytes / core::mem::size_of::<DWORD>() as core::ffi::c_uint);

        match (*param).class {
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_MATRIX_ROWS => {
                data = param_get_data_and_dirtify(effect, param, size * core::mem::size_of::<core::ffi::c_int>() as core::ffi::c_uint, (TRUE) as BOOL) as *mut DWORD;
                i = 0;
                while i < size {
                    set_number(
                        data.add(i as usize) as *mut core::ffi::c_void,
                        (*param).type_,
                        n.add(i as usize) as *const core::ffi::c_void,
                        D3DXPT_INT,
                    );
                    i += 1;
                }
                return D3D_OK;
            }
            D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!(b"Unhandled class %s.\n\0".as_ptr() as *const core::ffi::c_char, debug_d3dxparameter_class((*param).class));
            }
        }
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as *const core::ffi::c_char);

    return D3DERR_INVALIDCALL;
}
unsafe extern "system" fn d3dx_effect_GetIntArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, n: *mut INT, count: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !n.is_null()
        && !param.is_null()
        && ((*param).class == D3DXPC_SCALAR
            || (*param).class == D3DXPC_VECTOR
            || (*param).class == D3DXPC_MATRIX_ROWS
            || (*param).class == D3DXPC_MATRIX_COLUMNS)
    {
        let size: UINT = min!(count, (((*param).bytes as usize) / core::mem::size_of::<DWORD>()) as UINT);
        let mut i: UINT = 0;
        while i < size {
            set_number(
                n.add(i as usize) as *mut core::ffi::c_void,
                D3DXPT_INT,
                ((*param).data as *mut DWORD).add(i as usize) as *const core::ffi::c_void,
                (*param).type_,
            );
            i = i.wrapping_add(1);
        }
        return D3D_OK;
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as *const core::ffi::c_char);

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_SetFloat(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, mut f: f32) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !param.is_null() && (*param).element_count == 0 && (*param).rows == 1 && (*param).columns == 1
    {
        let mut value: DWORD = 0;

        set_number(
            core::ptr::addr_of_mut!(value) as *mut core::ffi::c_void,
            (*param).type_,
            core::ptr::addr_of_mut!(f) as *const core::ffi::c_void,
            D3DXPT_FLOAT,
        );
        *(param_get_data_and_dirtify(effect, param, core::mem::size_of::<f32>() as core::ffi::c_uint,
                (value != *((*param).data as *mut DWORD)) as BOOL) as *mut DWORD) = value;
        return D3D_OK;
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_GetFloat(
    iface: *mut ID3DXEffect,
    parameter: D3DXHANDLE,
    f: *mut f32,
) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);
    WINE_TRACE!("iface %p, parameter %p, f %p.\n", iface, parameter, f);
    if !f.is_null()
        && !param.is_null()
        && (*param).element_count == 0
        && (*param).columns == 1
        && (*param).rows == 1
    {
        set_number(
            f as *mut ::core::ffi::c_void,
            D3DXPT_FLOAT,
            (*param).data as *mut DWORD as *const ::core::ffi::c_void,
            (*param).type_,
        );
        WINE_TRACE!("Returning %f.\n", *f as ::core::ffi::c_double);
        return D3D_OK;
    }
    WINE_WARN!("Parameter not found.\n");
    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_SetFloatArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, f: *const core::ffi::c_float, count: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);
    let mut data: *mut DWORD;

    if !param.is_null() {
        let mut i: core::ffi::c_uint;
        let size: core::ffi::c_uint = min!(count as usize, ((*param).bytes as usize) / core::mem::size_of::<DWORD>()) as core::ffi::c_uint;

        match (*param).class as core::ffi::c_uint {
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_MATRIX_ROWS => {
                data = param_get_data_and_dirtify(effect, param, (size as usize * core::mem::size_of::<core::ffi::c_float>()) as core::ffi::c_uint, (TRUE) as BOOL) as *mut DWORD;
                i = 0;
                while i < size {
                    set_number(
                        data.add(i as usize) as *mut core::ffi::c_void,
                        (*param).type_,
                        f.add(i as usize) as *const core::ffi::c_void,
                        D3DXPT_FLOAT,
                    );
                    i = i.wrapping_add(1);
                }
                return D3D_OK;
            }
            D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!(b"Unhandled class %s.\n\0".as_ptr() as PCHAR, debug_d3dxparameter_class((*param).class));
            }
        }
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_GetFloatArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, f: *mut f32, count: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !f.is_null()
        && !param.is_null()
        && ((*param).class as ::core::ffi::c_uint == D3DXPC_SCALAR as ::core::ffi::c_uint
            || (*param).class as ::core::ffi::c_uint == D3DXPC_VECTOR as ::core::ffi::c_uint
            || (*param).class as ::core::ffi::c_uint == D3DXPC_MATRIX_ROWS as ::core::ffi::c_uint
            || (*param).class as ::core::ffi::c_uint == D3DXPC_MATRIX_COLUMNS as ::core::ffi::c_uint)
    {
        let mut i: ::core::ffi::c_uint = 0;
        let size: ::core::ffi::c_uint = min!(
            count as usize,
            ((*param).bytes as usize).wrapping_div(::core::mem::size_of::<DWORD>() as usize),
        ) as ::core::ffi::c_uint;

        i = 0 as ::core::ffi::c_uint;
        while i < size {
            set_number(
                f.offset(i as isize) as *mut ::core::ffi::c_void,
                D3DXPT_FLOAT,
                ((*param).data as *mut DWORD).offset(i as isize) as *const ::core::ffi::c_void,
                (*param).type_,
            );
            i = i.wrapping_add(1);
        }
        return D3D_OK;
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCSTR);

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_SetVector(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, vector: *const D3DXVECTOR4) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !param.is_null() && (*param).element_count == 0 {
        match (*param).class as core::ffi::c_uint {
            D3DXPC_SCALAR | D3DXPC_VECTOR => {
                if (*param).type_ as core::ffi::c_uint == D3DXPT_INT && (*param).bytes == 4 {
                    let mut tmp: DWORD = 0;

                    tmp = (max!(min!((*vector).z, 1.0f32), 0.0f32) * INT_FLOAT_MULTI) as DWORD;
                    tmp = tmp.wrapping_add(((max!(min!((*vector).y, 1.0f32), 0.0f32) * INT_FLOAT_MULTI) as DWORD) << 8);
                    tmp = tmp.wrapping_add(((max!(min!((*vector).x, 1.0f32), 0.0f32) * INT_FLOAT_MULTI) as DWORD) << 16);
                    tmp = tmp.wrapping_add(((max!(min!((*vector).w, 1.0f32), 0.0f32) * INT_FLOAT_MULTI) as DWORD) << 24);

                    *(param_get_data_and_dirtify(effect, param, core::mem::size_of::<core::ffi::c_int>() as core::ffi::c_uint, (TRUE) as BOOL) as *mut core::ffi::c_int) = tmp as core::ffi::c_int;
                    return D3D_OK;
                }
                if (*param).type_ as core::ffi::c_uint == D3DXPT_FLOAT {
                    memcpy(
                        param_get_data_and_dirtify(
                            effect,
                            param,
                            ((*param).columns as usize).wrapping_mul(core::mem::size_of::<core::ffi::c_float>()) as core::ffi::c_uint,
                            (TRUE) as BOOL,
                        ),
                        vector as *const core::ffi::c_void,
                        ((*param).columns as usize).wrapping_mul(core::mem::size_of::<core::ffi::c_float>()),
                    );
                    return D3D_OK;
                }

                set_vector(
                    param,
                    vector,
                    param_get_data_and_dirtify(
                        effect,
                        param,
                        ((*param).columns as usize).wrapping_mul(core::mem::size_of::<core::ffi::c_float>()) as core::ffi::c_uint,
                        (TRUE) as BOOL,
                    ),
                );
                return D3D_OK;
            }
            D3DXPC_MATRIX_ROWS | D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!("Unhandled class %s.\n", debug_d3dxparameter_class((*param).class));
            }
        }
    }

    WARN!("Parameter not found.\n");

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_GetVector(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, vector: *mut D3DXVECTOR4) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);
    if !vector.is_null() && !param.is_null() && (*param).element_count == 0 {
        match (*param).class {
            D3DXPC_SCALAR | D3DXPC_VECTOR => {
                if (*param).type_ == D3DXPT_INT && (*param).bytes == 4 {
                    (*vector).x = (((*((*param).data as *mut i32) & 0xff0000) >> 16) as FLOAT * INT_FLOAT_MULTI_INVERSE) as FLOAT;
                    (*vector).y = (((*((*param).data as *mut i32) & 0xff00) >> 8) as FLOAT * INT_FLOAT_MULTI_INVERSE) as FLOAT;
                    (*vector).z = ((*((*param).data as *mut i32) & 0xff) as FLOAT * INT_FLOAT_MULTI_INVERSE) as FLOAT;
                    (*vector).w = (((*((*param).data as *mut i32) as u32 & 0xff000000) >> 24) as FLOAT * INT_FLOAT_MULTI_INVERSE) as FLOAT;
                    return D3D_OK;
                }
                get_vector(param, vector);
                return D3D_OK;
            }
            D3DXPC_MATRIX_ROWS | D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!(b"Unhandled class %s.\n\0".as_ptr() as PCHAR, debug_d3dxparameter_class((*param).class));
            }
        }
    }
    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);
    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_SetVectorArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, vector: *const D3DXVECTOR4, count: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !param.is_null() && (*param).element_count != 0 && (*param).element_count >= count {
        let mut i: core::ffi::c_uint;
        let mut data: *mut BYTE;

        match (*param).class as core::ffi::c_uint {
            D3DXPC_VECTOR => {
                data = param_get_data_and_dirtify(effect, param, count.wrapping_mul((*param).columns).wrapping_mul(core::mem::size_of::<f32>() as UINT), (TRUE) as BOOL) as *mut BYTE;

                if (*param).type_ as core::ffi::c_uint == D3DXPT_FLOAT {
                    if (*param).columns == 4 {
                        memcpy(
                            data as *mut core::ffi::c_void,
                            vector as *const core::ffi::c_void,
                            (count.wrapping_mul(4 as UINT) as usize).wrapping_mul(core::mem::size_of::<f32>()),
                        );
                    } else {
                        i = 0;
                        while i < count {
                            memcpy(
                                (data as *mut f32).offset((*param).columns.wrapping_mul(i) as isize) as *mut core::ffi::c_void,
                                vector.offset(i as isize) as *const core::ffi::c_void,
                                ((*param).columns as usize).wrapping_mul(core::mem::size_of::<f32>()),
                            );
                            i = i.wrapping_add(1);
                        }
                    }
                    return D3D_OK;
                }

                i = 0;
                while i < count {
                    set_vector(
                        (*param).members.offset(i as isize),
                        vector.offset(i as isize),
                        data.offset((i.wrapping_mul((*param).columns) as usize).wrapping_mul(core::mem::size_of::<f32>()) as isize) as *mut core::ffi::c_void,
                    );
                    i = i.wrapping_add(1);
                }

                return D3D_OK;
            }

            D3DXPC_SCALAR | D3DXPC_MATRIX_ROWS | D3DXPC_OBJECT | D3DXPC_STRUCT => {}

            _ => {
                FIXME!("Unhandled class %s.\n", debug_d3dxparameter_class((*param).class));
            }
        }
    }

    WARN!("Parameter not found.\n");

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_GetVectorArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, vector: *mut D3DXVECTOR4, count: UINT) -> HRESULT {
    let effect = impl_from_ID3DXEffect(iface);
    let param = get_valid_parameter(effect, parameter);

    if count == 0 {
        return D3D_OK;
    }

    if !vector.is_null() && !param.is_null() && count <= (*param).element_count {
        let mut i: UINT;

        match (*param).class {
            D3DXPC_VECTOR => {
                i = 0;
                while i < count {
                    get_vector(
                        (*param).members.add(i as usize),
                        vector.add(i as usize),
                    );
                    i = i.wrapping_add(1);
                }
                return D3D_OK;
            }
            D3DXPC_SCALAR | D3DXPC_MATRIX_ROWS | D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!(
                    b"Unhandled class %s.\n\0".as_ptr() as PCHAR,
                    debug_d3dxparameter_class((*param).class),
                );
            }
        }
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_SetMatrix(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, matrix: *const D3DXMATRIX) -> HRESULT {
    let effect = impl_from_ID3DXEffect(iface);
    let param = get_valid_parameter(effect, parameter);

    if !param.is_null() && (*param).element_count == 0 {
        match (*param).class {
            D3DXPC_MATRIX_ROWS => {
                set_matrix(
                    param,
                    matrix,
                    param_get_data_and_dirtify(
                        effect,
                        param,
                        ((*param).rows.wrapping_mul((*param).columns) as usize)
                            .wrapping_mul(core::mem::size_of::<f32>()) as core::ffi::c_uint,
                        (TRUE) as BOOL,
                    ),
                );
                return D3D_OK;
            }
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!("Unhandled class %s.\n", debug_d3dxparameter_class((*param).class));
            }
        }
    }

    WARN!("Parameter not found.\n");

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_GetMatrix(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, matrix: *mut D3DXMATRIX) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !matrix.is_null() && !param.is_null() && (*param).element_count == 0 {
        match (*param).class {
            D3DXPC_MATRIX_ROWS => {
                get_matrix(param, matrix, (FALSE) as BOOL);
                return D3D_OK;
            }
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!(b"Unhandled class %s.\n\0".as_ptr() as PCHAR, debug_d3dxparameter_class((*param).class));
            }
        }
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_SetMatrixArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, matrix: *const D3DXMATRIX, count: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !param.is_null() && (*param).element_count >= count {
        let mut i: core::ffi::c_uint;
        let mut data: *mut BYTE;

        match (*param).class {
            D3DXPC_MATRIX_ROWS => {
                data = param_get_data_and_dirtify(
                    effect,
                    param,
                    (count.wrapping_mul((*param).rows).wrapping_mul((*param).columns) as usize)
                        .wrapping_mul(core::mem::size_of::<core::ffi::c_float>() as usize) as UINT,
                    (TRUE) as BOOL,
                ) as *mut BYTE;

                i = 0;
                while i < count {
                    set_matrix(
                        (*param).members.offset(i as isize) as *mut d3dx_parameter,
                        matrix.offset(i as isize) as *const D3DXMATRIX,
                        data.offset(
                            (i.wrapping_mul((*param).rows).wrapping_mul((*param).columns) as usize)
                                .wrapping_mul(core::mem::size_of::<core::ffi::c_float>() as usize)
                                as isize,
                        ) as *mut core::ffi::c_void,
                    );
                    i = i.wrapping_add(1);
                }

                return D3D_OK;
            }
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!(
                    b"Unhandled class %s.\n\0".as_ptr() as *const core::ffi::c_char,
                    debug_d3dxparameter_class((*param).class),
                );
            }
        }
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as *const core::ffi::c_char);

    return D3DERR_INVALIDCALL;
}
unsafe extern "system" fn d3dx_effect_GetMatrixArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, matrix: *mut D3DXMATRIX, count: UINT) -> HRESULT {
    let effect = impl_from_ID3DXEffect(iface);
    let param = get_valid_parameter(effect, parameter);

    if count == 0 {
        return D3D_OK;
    }

    if !matrix.is_null() && !param.is_null() && count <= (*param).element_count {
        let mut i: core::ffi::c_uint = 0;

        match (*param).class {
            D3DXPC_MATRIX_ROWS => {
                i = 0;
                while i < count {
                    get_matrix(
                        (*param).members.offset(i as isize) as *mut d3dx_parameter,
                        matrix.offset(i as isize) as *mut D3DXMATRIX,
                        (FALSE) as BOOL,
                    );
                    i = i.wrapping_add(1);
                }
                return D3D_OK;
            }
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!(
                    b"Unhandled class %s.\n\0".as_ptr() as PCHAR,
                    debug_d3dxparameter_class((*param).class),
                );
            }
        }
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_SetMatrixPointerArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, matrix: *mut *const D3DXMATRIX, count: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !param.is_null() && count <= (*param).element_count {
        let mut i: core::ffi::c_uint;
        let mut data: *mut BYTE;

        match (*param).class {
            D3DXPC_MATRIX_ROWS => {
                data = param_get_data_and_dirtify(
                    effect,
                    param,
                    count * (*param).rows * (*param).columns * core::mem::size_of::<f32>() as core::ffi::c_uint,
                    (TRUE) as BOOL,
                ) as *mut BYTE;

                i = 0;
                while i < count {
                    set_matrix(
                        (*param).members.add(i as usize),
                        *matrix.add(i as usize),
                        data.add(i as usize * (*param).rows as usize * (*param).columns as usize * core::mem::size_of::<f32>()) as *mut core::ffi::c_void,
                    );
                    i += 1;
                }

                return D3D_OK;
            }
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_OBJECT => {}
            _ => {
                FIXME!(b"Unhandled class %s.\n\0".as_ptr() as PCHAR, debug_d3dxparameter_class((*param).class));
            }
        }
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_GetMatrixPointerArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, matrix: *mut *mut D3DXMATRIX, count: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if count == 0 {
        return D3D_OK;
    }

    if !param.is_null() && !matrix.is_null() && count <= (*param).element_count {
        let mut i: UINT;

        match (*param).class {
            D3DXPC_MATRIX_ROWS => {
                i = 0;
                while i < count {
                    get_matrix(
                        core::ptr::addr_of_mut!(*(*param).members.add(i as usize)),
                        *matrix.add(i as usize),
                        (FALSE) as BOOL,
                    );
                    i = i.wrapping_add(1);
                }
                return D3D_OK;
            }
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_OBJECT => {}
            _ => {
                FIXME!(b"Unhandled class %s.\n\0".as_ptr() as PCHAR, debug_d3dxparameter_class((*param).class));
            }
        }
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_SetMatrixTranspose(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, matrix: *const D3DXMATRIX) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !param.is_null() && (*param).element_count == 0 {
        match (*param).class as core::ffi::c_uint {
            D3DXPC_MATRIX_ROWS => {
                set_matrix_transpose(
                    param,
                    matrix,
                    param_get_data_and_dirtify(
                        effect,
                        param,
                        ((*param).rows.wrapping_mul((*param).columns) as usize)
                            .wrapping_mul(core::mem::size_of::<core::ffi::c_float>() as usize)
                            as core::ffi::c_uint,
                        (TRUE) as BOOL,
                    ),
                );
                return D3D_OK;
            }
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!("Unhandled class %s.\n", debug_d3dxparameter_class((*param).class));
            }
        }
    }

    WARN!("Parameter not found.\n");

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_GetMatrixTranspose(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, matrix: *mut D3DXMATRIX) -> HRESULT {
    let effect = impl_from_ID3DXEffect(iface);
    let param = get_valid_parameter(effect, parameter);

    if !matrix.is_null() && !param.is_null() && (*param).element_count == 0 {
        match (*param).class {
            D3DXPC_SCALAR | D3DXPC_VECTOR => {
                get_matrix(param, matrix, (FALSE) as BOOL);
                return D3D_OK;
            }
            D3DXPC_MATRIX_ROWS => {
                get_matrix(param, matrix, (TRUE) as BOOL);
                return D3D_OK;
            }
            D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!("Unhandled class %s.\n", debug_d3dxparameter_class((*param).class));
            }
        }
    }

    WARN!("Parameter not found.\n");

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_SetMatrixTransposeArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, matrix: *const D3DXMATRIX, count: UINT) -> HRESULT {
    let effect = impl_from_ID3DXEffect(iface);
    let param = get_valid_parameter(effect, parameter);

    if !param.is_null() && (*param).element_count >= count {
        let mut i: core::ffi::c_uint;
        let mut data: *mut BYTE;

        match (*param).class as core::ffi::c_uint {
            D3DXPC_MATRIX_ROWS => {
                data = param_get_data_and_dirtify(
                    effect,
                    param,
                    (count.wrapping_mul((*param).rows).wrapping_mul((*param).columns) as usize)
                        .wrapping_mul(core::mem::size_of::<core::ffi::c_float>() as usize) as UINT,
                    (TRUE) as BOOL,
                ) as *mut BYTE;

                i = 0;
                while i < count {
                    set_matrix_transpose(
                        (*param).members.offset(i as isize) as *mut d3dx_parameter,
                        matrix.offset(i as isize) as *const D3DXMATRIX,
                        data.offset(
                            (i.wrapping_mul((*param).rows).wrapping_mul((*param).columns) as usize)
                                .wrapping_mul(core::mem::size_of::<core::ffi::c_float>() as usize)
                                as isize,
                        ) as *mut core::ffi::c_void,
                    );
                    i = i.wrapping_add(1);
                }

                return D3D_OK;
            }
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!("Unhandled class %s.\n", debug_d3dxparameter_class((*param).class));
            }
        }
    }

    WARN!("Parameter not found.\n");

    return D3DERR_INVALIDCALL;
}
unsafe extern "system" fn d3dx_effect_GetMatrixTransposeArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, matrix: *mut D3DXMATRIX, count: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if count == 0 {
        return D3D_OK;
    }

    if !matrix.is_null() && !param.is_null() && count <= (*param).element_count {
        let mut i: UINT;

        match (*param).class {
            D3DXPC_MATRIX_ROWS => {
                i = 0;
                while i < count {
                    get_matrix(
                        (*param).members.add(i as usize) as *mut d3dx_parameter,
                        matrix.add(i as usize) as *mut D3DXMATRIX,
                        (TRUE) as BOOL,
                    );
                    i = i.wrapping_add(1);
                }
                return D3D_OK;
            }
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_OBJECT | D3DXPC_STRUCT => {}
            _ => {
                FIXME!(b"Unhandled class %s.\n\0".as_ptr() as PCHAR, debug_d3dxparameter_class((*param).class));
            }
        }
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_SetMatrixTransposePointerArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, matrix: *mut *const D3DXMATRIX, count: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !param.is_null() && count <= (*param).element_count {
        let mut i: core::ffi::c_uint;
        let mut data: *mut BYTE;

        match (*param).class as core::ffi::c_uint {
            D3DXPC_MATRIX_ROWS => {
                data = param_get_data_and_dirtify(
                    effect,
                    param,
                    ((count as core::ffi::c_uint)
                        .wrapping_mul((*param).rows)
                        .wrapping_mul((*param).columns) as usize)
                        .wrapping_mul(core::mem::size_of::<core::ffi::c_float>() as usize) as core::ffi::c_uint,
                    (TRUE) as BOOL,
                ) as *mut BYTE;

                i = 0;
                while i < count {
                    set_matrix_transpose(
                        (*param).members.offset(i as isize) as *mut d3dx_parameter,
                        *matrix.offset(i as isize),
                        data.offset(
                            (i.wrapping_mul((*param).rows).wrapping_mul((*param).columns) as usize)
                                .wrapping_mul(core::mem::size_of::<core::ffi::c_float>() as usize)
                                as isize,
                        ) as *mut core::ffi::c_void,
                    );
                    i = i.wrapping_add(1);
                }

                return D3D_OK;
            }
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_OBJECT => {}
            _ => {
                FIXME!(
                    b"Unhandled class %s.\n\0".as_ptr() as PCHAR,
                    debug_d3dxparameter_class((*param).class),
                );
            }
        }
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_GetMatrixTransposePointerArray(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, matrix: *mut *mut D3DXMATRIX, count: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if count == 0 {
        return D3D_OK;
    }

    if !matrix.is_null() && !param.is_null() && count <= (*param).element_count {
        let mut i: UINT;

        match (*param).class as u32 {
            D3DXPC_MATRIX_ROWS => {
                i = 0;
                while i < count {
                    get_matrix(
                        core::ptr::addr_of_mut!(*(*param).members.add(i as usize)),
                        *matrix.add(i as usize),
                        (TRUE) as BOOL,
                    );
                    i = i.wrapping_add(1);
                }
                return D3D_OK;
            }
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_OBJECT => {}
            _ => {
                FIXME!(
                    b"Unhandled class %s.\n\0".as_ptr() as PCHAR,
                    debug_d3dxparameter_class((*param).class),
                );
            }
        }
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_SetString(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, string: *const core::ffi::c_char) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !param.is_null() && (*param).type_ == D3DXPT_STRING {
        return set_string(
            param_get_data_and_dirtify(effect, param, core::mem::size_of::<*mut core::ffi::c_void>() as core::ffi::c_uint, (TRUE) as BOOL) as *mut PCHAR,
            string,
        );
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_GetString(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, string: *mut *const core::ffi::c_char) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !string.is_null() && !param.is_null() && (*param).element_count == 0 && (*param).type_ == D3DXPT_STRING {
        *string = *((*param).data as *const *const core::ffi::c_char);
        return D3D_OK;
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_SetTexture(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, texture: *mut IDirect3DBaseTexture9) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !param.is_null() && (*param).element_count == 0
        && ((*param).type_ == D3DXPT_TEXTURE || (*param).type_ == D3DXPT_TEXTURE1D
            || (*param).type_ == D3DXPT_TEXTURE2D || (*param).type_ == D3DXPT_TEXTURE3D
            || (*param).type_ == D3DXPT_TEXTURECUBE)
    {
        let data: *mut *mut IDirect3DBaseTexture9 = param_get_data_and_dirtify(
            effect,
            param,
            core::mem::size_of::<*mut core::ffi::c_void>() as core::ffi::c_uint,
            (texture != *((*param).data as *mut *mut IDirect3DBaseTexture9)) as BOOL,
        ) as *mut *mut IDirect3DBaseTexture9;
        let old_texture: *mut IDirect3DBaseTexture9 = *data;

        *data = texture;

        if texture == old_texture {
            return D3D_OK;
        }

        if !texture.is_null() {
            IDirect3DBaseTexture9_AddRef(texture);
        }
        if !old_texture.is_null() {
            IDirect3DBaseTexture9_Release(old_texture);
        }

        return D3D_OK;
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as *const core::ffi::c_char);

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_GetTexture(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, texture: *mut *mut IDirect3DBaseTexture9) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !texture.is_null()
        && !param.is_null()
        && (*param).element_count == 0
        && ((*param).type_ as ::core::ffi::c_uint == D3DXPT_TEXTURE as ::core::ffi::c_uint
            || (*param).type_ as ::core::ffi::c_uint == D3DXPT_TEXTURE1D as ::core::ffi::c_uint
            || (*param).type_ as ::core::ffi::c_uint == D3DXPT_TEXTURE2D as ::core::ffi::c_uint
            || (*param).type_ as ::core::ffi::c_uint == D3DXPT_TEXTURE3D as ::core::ffi::c_uint
            || (*param).type_ as ::core::ffi::c_uint == D3DXPT_TEXTURECUBE as ::core::ffi::c_uint)
    {
        *texture = *((*param).data as *mut *mut IDirect3DBaseTexture9);
        if !(*texture).is_null() {
            IDirect3DBaseTexture9_AddRef(*texture);
        }
        return D3D_OK;
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_GetPixelShader(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, shader: *mut *mut IDirect3DPixelShader9) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    if !shader.is_null() && !param.is_null() && (*param).element_count == 0 && (*param).type_ == D3DXPT_PIXELSHADER {
        *shader = *((*param).data as *mut *mut IDirect3DPixelShader9);
        if !(*shader).is_null() {
            IDirect3DPixelShader9_AddRef(*shader);
        }
        return D3D_OK;
    }

    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);

    return D3DERR_INVALIDCALL;
}

unsafe extern "system" fn d3dx_effect_GetVertexShader(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, shader: *mut *mut IDirect3DVertexShader9) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);
    if !shader.is_null() && !param.is_null() && (*param).element_count == 0 && (*param).type_ == D3DXPT_VERTEXSHADER {
        *shader = *((*param).data as *mut *mut IDirect3DVertexShader9);
        if !(*shader).is_null() {
            IDirect3DVertexShader9_AddRef(*shader);
        }
        return D3D_OK;
    }
    WARN!(b"Parameter not found.\n\0".as_ptr() as PCHAR);
    return D3DERR_INVALIDCALL;
}
unsafe extern "system" fn d3dx_effect_SetArrayRange(
    iface: *mut ID3DXEffect,
    parameter: D3DXHANDLE,
    start: UINT,
    end: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, start %u, end %u stub.\n", iface, parameter, start, end);
    E_NOTIMPL
}

unsafe extern "system" fn d3dx_effect_GetPool(iface: *mut ID3DXEffect, pool: *mut *mut ID3DXEffectPool) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);

    if pool.is_null() {
        WARN!("Invalid argument supplied.\n");
        return D3DERR_INVALIDCALL;
    }

    *pool = core::ptr::null_mut();
    if !(*effect).pool.is_null() {
        *pool = core::ptr::addr_of_mut!((*(*effect).pool).ID3DXEffectPool_iface);
        (*(**pool).lpVtbl).AddRef.unwrap_unchecked()(*pool);
    }

    S_OK
}

unsafe extern "system" fn d3dx_effect_SetTechnique(iface: *mut ID3DXEffect, technique: D3DXHANDLE) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let tech: *mut d3dx_technique = get_valid_technique(effect, technique);
    if !tech.is_null() {
        (*effect).active_technique = tech;
        return D3D_OK;
    }
    WARN!("Technique not found.\n");
    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_GetCurrentTechnique(iface: *mut ID3DXEffect) -> D3DXHANDLE {
    let This: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    TRACE!("iface %p\n", This);

    return get_technique_handle((*This).active_technique);
}
unsafe extern "system" fn d3dx_effect_ValidateTechnique(iface: *mut ID3DXEffect, technique: D3DXHANDLE) -> HRESULT {
    FIXME!("iface %p, technique %p semi-stub.\n", iface, technique);
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let tech: *mut d3dx_technique = get_valid_technique(effect, technique);
    let mut ret: HRESULT = D3D_OK;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    'done: {
        if tech.is_null() {
            ret = D3DERR_INVALIDCALL;
            break 'done;
        }
        i = 0;
        while i < (*tech).pass_count {
            let pass: *mut d3dx_pass = (*tech).passes.offset(i as isize);
            j = 0;
            while j < (*pass).state_count {
                let state: *mut d3dx_state = (*pass).states.offset(j as isize);
                if state_table[(*state).operation as usize].class as ::core::ffi::c_uint
                    == SC_VERTEXSHADER as ::core::ffi::c_uint
                    || state_table[(*state).operation as usize].class as ::core::ffi::c_uint
                        == SC_PIXELSHADER as ::core::ffi::c_uint
                {
                    let mut param: *mut d3dx_parameter = core::ptr::null_mut::<d3dx_parameter>();
                    let mut param_value: *mut ::core::ffi::c_void =
                        core::ptr::null_mut::<::core::ffi::c_void>();
                    let mut param_dirty: BOOL = 0;
                    let hr: HRESULT = d3dx9_get_param_value_ptr(
                        pass,
                        (*pass).states.offset(j as isize),
                        &raw mut param_value,
                        &raw mut param,
                        (FALSE) as BOOL,
                        &raw mut param_dirty,
                    );
                    if hr < 0 {
                        return hr;
                    }
                    if (*param).object_id != 0
                        && (*(*effect).objects.offset((*param).object_id as isize)).creation_failed
                            != 0
                    {
                        ret = E_FAIL;
                        break 'done;
                    }
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    ret
}
unsafe extern "system" fn d3dx_effect_FindNextValidTechnique(iface: *mut ID3DXEffect, technique: D3DXHANDLE, next_technique: *mut D3DXHANDLE) -> HRESULT {
    TRACE!("iface %p, technique %p, next_technique %p.\n", iface, technique, next_technique);
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let mut prev_tech: *mut d3dx_technique;
    let mut tech: *mut d3dx_technique;
    let mut i: u32;

    if !technique.is_null() {
        prev_tech = get_valid_technique(effect, technique);
        if prev_tech.is_null() {
            return D3DERR_INVALIDCALL;
        }
        i = 0;
        while i < (*effect).technique_count {
            tech = (*effect).techniques.add(i as usize);
            if tech == prev_tech {
                i += 1;
                break;
            }
            i += 1;
        }
    } else {
        i = 0;
    }

    while i < (*effect).technique_count {
        tech = (*effect).techniques.add(i as usize);
        if d3dx_effect_ValidateTechnique(iface, get_technique_handle(tech)) >= 0 {
            *next_technique = get_technique_handle(tech);
            return D3D_OK;
        }
        i += 1;
    }

    *next_technique = core::ptr::null_mut();
    S_FALSE
}
unsafe extern "C" fn walk_param_eval_dep(param_eval: *mut d3dx_param_eval, param_func: walk_parameter_dep_func, data: *mut core::ffi::c_void) -> BOOL {
    let mut params: *mut *mut d3dx_parameter = core::ptr::null_mut();
    let mut i: u32;
    let mut param_count: u32;

    if param_eval.is_null() {
        return (FALSE) as BOOL;
    }

    params = (*param_eval).shader_inputs.inputs_param;
    param_count = (*param_eval).shader_inputs.input_count;
    i = 0;
    while i < param_count {
        if walk_parameter_dep(*params.add(i as usize), param_func, data) != 0 {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }

    params = (*param_eval).pres.inputs.inputs_param;
    param_count = (*param_eval).pres.inputs.input_count;
    i = 0;
    while i < param_count {
        if walk_parameter_dep(*params.add(i as usize), param_func, data) != 0 {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }

    (FALSE as i32)
}
unsafe extern "C" fn walk_state_dep(state: *mut d3dx_state, param_func: walk_parameter_dep_func, data: *mut core::ffi::c_void) -> BOOL {
    if (*state).type_ == ST_CONSTANT && is_param_type_sampler((*state).parameter.type_) != 0 {
        if walk_parameter_dep(core::ptr::addr_of_mut!((*state).parameter), param_func, data) != 0 {
            return (TRUE) as BOOL;
        }
    } else if (*state).type_ == ST_ARRAY_SELECTOR || (*state).type_ == ST_PARAMETER {
        if walk_parameter_dep((*state).referenced_param, param_func, data) != 0 {
            return (TRUE) as BOOL;
        }
    }
    walk_param_eval_dep((*state).parameter.param_eval, param_func, data)
}
unsafe extern "C" fn walk_parameter_dep(param: *mut d3dx_parameter, param_func: walk_parameter_dep_func, data: *mut core::ffi::c_void) -> BOOL {
    let mut param = core::ptr::addr_of_mut!((*(*param).top_level_param).param);
    let mut i: core::ffi::c_uint;
    let mut member_count: core::ffi::c_uint;

    if param_func.unwrap_unchecked()(data, param) != 0 {
        return (TRUE) as BOOL;
    }

    if walk_param_eval_dep((*param).param_eval, param_func, data) != 0 {
        return (TRUE) as BOOL;
    }

    if (*param).class as core::ffi::c_uint == D3DXPC_OBJECT as core::ffi::c_uint
        && is_param_type_sampler((*param).type_) != 0
    {
        let mut sampler: *mut d3dx_sampler;
        let mut sampler_idx: core::ffi::c_uint;
        let samplers_count: core::ffi::c_uint = max!((*param).element_count, 1);

        sampler_idx = 0;
        while sampler_idx < samplers_count {
            sampler = (if (*param).element_count != 0 {
                (*(*param).members.add(sampler_idx as usize)).data
            } else {
                (*param).data
            }) as *mut d3dx_sampler;
            i = 0;
            while i < (*sampler).state_count {
                if walk_state_dep((*sampler).states.add(i as usize), param_func, data) != 0 {
                    return (TRUE) as BOOL;
                }
                i = i.wrapping_add(1);
            }
            sampler_idx = sampler_idx.wrapping_add(1);
        }
        return (FALSE) as BOOL;
    }

    member_count = if (*param).element_count != 0 {
        (*param).element_count
    } else {
        (*param).member_count
    };
    i = 0;
    while i < member_count {
        if walk_param_eval_dep((*(*param).members.add(i as usize)).param_eval, param_func, data) != 0 {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }

    (FALSE as i32)
}
unsafe extern "C" fn is_parameter_used(param: *mut d3dx_parameter, tech: *mut d3dx_technique) -> BOOL {
    let mut i: core::ffi::c_uint;
    let mut j: core::ffi::c_uint;
    let mut pass: *mut d3dx_pass;

    if tech.is_null() || param.is_null() {
        return (FALSE) as BOOL;
    }

    i = 0;
    while i < (*tech).pass_count {
        pass = (*tech).passes.add(i as usize);
        j = 0;
        while j < (*pass).state_count {
            if walk_state_dep(
                (*pass).states.add(j as usize),
                Some(is_same_parameter),
                param as *mut core::ffi::c_void,
            ) != 0
            {
                return (TRUE) as BOOL;
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    return (FALSE) as BOOL;
}

unsafe extern "system" fn d3dx_effect_IsParameterUsed(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, technique: D3DXHANDLE) -> BOOL {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);
    let tech: *mut d3dx_technique = get_valid_technique(effect, technique);
    let ret: BOOL;

    ret = is_parameter_used(param, tech);
    return ret;
}

unsafe extern "system" fn d3dx_effect_Begin(iface: *mut ID3DXEffect, passes: *mut UINT, flags: DWORD) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let technique: *mut d3dx_technique = (*effect).active_technique;

    if !technique.is_null() {
        if flags & !(D3DXFX_DONOTSAVESTATE | D3DXFX_DONOTSAVESAMPLERSTATE | D3DXFX_DONOTSAVESHADERSTATE) as DWORD != 0 {
            WARN!(b"Invalid flags %#lx specified.\n\0" as *const u8 as *const ::core::ffi::c_char, flags);
        }

        if flags & D3DXFX_DONOTSAVESTATE as DWORD != 0 {
        } else {
            let mut hr: HRESULT = 0;
            let mut i: UINT = 0;

            if (*technique).saved_state.is_null() {
                let manager: *mut ID3DXEffectStateManager = (*effect).manager;
                (*effect).manager = core::ptr::null_mut();

                hr = IDirect3DDevice9_BeginStateBlock((*effect).device);
                if hr < 0 {
                    ERR!(b"BeginStateBlock failed, hr %#lx.\n\0" as *const u8 as *const ::core::ffi::c_char, hr);
                }

                i = 0;
                while i < (*technique).pass_count {
                    d3dx9_apply_pass_states(effect, (*technique).passes.add(i as usize), TRUE as BOOL);
                    i = i.wrapping_add(1);
                }

                hr = IDirect3DDevice9_EndStateBlock((*effect).device, &raw mut (*technique).saved_state);
                if hr < 0 {
                    ERR!(b"EndStateBlock failed, hr %#lx.\n\0" as *const u8 as *const ::core::ffi::c_char, hr);
                }

                (*effect).manager = manager;
            }

            hr = IDirect3DStateBlock9_Capture((*technique).saved_state);
            if hr < 0 {
                ERR!(b"StateBlock Capture failed, hr %#lx.\n\0" as *const u8 as *const ::core::ffi::c_char, hr);
            }
        }

        if !passes.is_null() {
            *passes = (*technique).pass_count;
        }
        (*effect).started = TRUE as BOOL;
        (*effect).begin_flags = flags;

        return D3D_OK as HRESULT;
    }

    WARN!(b"Invalid argument supplied.\n\0" as *const u8 as *const ::core::ffi::c_char);

    return D3DERR_INVALIDCALL as HRESULT;
}
unsafe extern "system" fn d3dx_effect_BeginPass(iface: *mut ID3DXEffect, pass: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let technique: *mut d3dx_technique = (*effect).active_technique;

    if (*effect).started == 0 {
        WARN!(b"Effect is not started, returning D3DERR_INVALIDCALL.\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    if !technique.is_null() && pass < (*technique).pass_count && (*effect).active_pass.is_null() {
        let hr: HRESULT;

        memset(
            core::ptr::addr_of_mut!((*effect).current_light) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<[D3DLIGHT9; 8]>(),
        );
        memset(
            core::ptr::addr_of_mut!((*effect).current_material) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<D3DMATERIAL9>(),
        );

        hr = d3dx9_apply_pass_states(
            effect,
            (*technique).passes.add(pass as usize),
            (TRUE) as BOOL,
        );
        if hr >= 0 {
            (*effect).active_pass = (*technique).passes.add(pass as usize);
        }
        return hr;
    }

    WARN!(b"Invalid argument supplied.\n\0".as_ptr() as PCHAR);

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_CommitChanges(iface: *mut ID3DXEffect) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    if (*effect).active_pass.is_null() {
        WARN!("Called without an active pass.\n");
        return D3D_OK;
    }
    d3dx9_apply_pass_states(effect, (*effect).active_pass, (FALSE) as BOOL)
}

unsafe extern "system" fn d3dx_effect_EndPass(iface: *mut ID3DXEffect) -> HRESULT {
    let This: *mut d3dx_effect = impl_from_ID3DXEffect(iface);

    if !(*This).active_pass.is_null() {
        (*This).active_pass = core::ptr::null_mut();
        return D3D_OK;
    }

    WARN!(b"Invalid call.\n\0".as_ptr() as PCHAR);

    D3DERR_INVALIDCALL
}

unsafe extern "system" fn d3dx_effect_End(iface: *mut ID3DXEffect) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let technique: *mut d3dx_technique = (*effect).active_technique;

    if (*effect).started == 0 {
        return D3D_OK;
    }

    if ((*effect).begin_flags & D3DXFX_DONOTSAVESTATE) != 0 {
    } else {
        let mut hr: HRESULT = 0;

        if !technique.is_null() && !(*technique).saved_state.is_null() {
            hr = IDirect3DStateBlock9_Apply((*technique).saved_state as *mut IDirect3DStateBlock9);
            if hr < 0 {
                ERR!(b"State block apply failed, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
            }
        } else {
            ERR!(b"No saved state.\n\0".as_ptr() as PCHAR);
        }
    }

    (*effect).started = (FALSE as i32);

    D3D_OK
}

unsafe extern "system" fn d3dx_effect_GetDevice(iface: *mut ID3DXEffect, device: *mut *mut IDirect3DDevice9) -> HRESULT {
    let This: *mut d3dx_effect = impl_from_ID3DXEffect(iface);

    if device.is_null() {
        WARN!(b"Invalid argument supplied.\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    IDirect3DDevice9_AddRef((*This).device);

    *device = (*This).device;

    return S_OK;
}

unsafe extern "C" fn param_on_lost_device(_data: *mut ::core::ffi::c_void, param: *mut d3dx_parameter) -> BOOL {
    let mut volume_texture: *mut IDirect3DVolumeTexture9;
    let mut cube_texture: *mut IDirect3DCubeTexture9;
    let mut texture: *mut IDirect3DTexture9;
    let mut surface_desc: D3DSURFACE_DESC = core::mem::zeroed();
    let mut volume_desc: D3DVOLUME_DESC = core::mem::zeroed();

    if (*param).class == D3DXPC_OBJECT && (*param).element_count == 0 {
        let t = (*param).type_;
        if t == D3DXPT_TEXTURE || t == D3DXPT_TEXTURE1D || t == D3DXPT_TEXTURE2D {
            texture = *((*param).data as *mut *mut IDirect3DTexture9);
            if texture.is_null() {
                return (FALSE) as BOOL;
            }
            IDirect3DTexture9_GetLevelDesc(texture, 0, &mut surface_desc);
            if surface_desc.Pool != D3DPOOL_DEFAULT {
                return (FALSE) as BOOL;
            }
        } else if t == D3DXPT_TEXTURE3D {
            volume_texture = *((*param).data as *mut *mut IDirect3DVolumeTexture9);
            if volume_texture.is_null() {
                return (FALSE) as BOOL;
            }
            IDirect3DVolumeTexture9_GetLevelDesc(volume_texture, 0, &mut volume_desc);
            if volume_desc.Pool != D3DPOOL_DEFAULT {
                return (FALSE) as BOOL;
            }
        } else if t == D3DXPT_TEXTURECUBE {
            cube_texture = *((*param).data as *mut *mut IDirect3DCubeTexture9);
            if cube_texture.is_null() {
                return (FALSE) as BOOL;
            }
            IDirect3DCubeTexture9_GetLevelDesc(cube_texture, 0, &mut surface_desc);
            if surface_desc.Pool != D3DPOOL_DEFAULT {
                return (FALSE) as BOOL;
            }
        } else {
            return (FALSE) as BOOL;
        }
        IUnknown_Release(*((*param).data as *mut *mut IUnknown));
        *((*param).data as *mut *mut IUnknown) = core::ptr::null_mut();
    }
    return (FALSE) as BOOL;
}

unsafe extern "system" fn d3dx_effect_OnLostDevice(iface: *mut ID3DXEffect) -> HRESULT {
    TRACE!("iface %p.\n", iface);
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let mut i: ::core::ffi::c_uint;

    i = 0 as ::core::ffi::c_uint;
    while i < (*effect).params.count {
        walk_parameter_tree(
            core::ptr::addr_of_mut!((*(*effect).params.parameters.offset(i as isize)).param),
            Some(
                param_on_lost_device
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut d3dx_parameter) -> BOOL,
            ),
            core::ptr::null_mut(),
        );
        i = i.wrapping_add(1);
    }

    D3D_OK
}

unsafe extern "system" fn d3dx_effect_OnResetDevice(iface: *mut ID3DXEffect) -> HRESULT {
    let This: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    FIXME!("(%p)->(): stub\n", This);
    E_NOTIMPL
}

unsafe extern "system" fn d3dx_effect_SetStateManager(iface: *mut ID3DXEffect, manager: *mut ID3DXEffectStateManager) -> HRESULT {
    let This: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    TRACE!("iface %p, manager %p\n", This, manager);

    if !manager.is_null() {
        IUnknown_AddRef(manager as *mut _);
    }
    if !(*This).manager.is_null() {
        IUnknown_Release((*This).manager as *mut _);
    }

    (*This).manager = manager;

    return D3D_OK;
}

unsafe extern "system" fn d3dx_effect_GetStateManager(iface: *mut ID3DXEffect, manager: *mut *mut ID3DXEffectStateManager) -> HRESULT {
    let This: *mut d3dx_effect = impl_from_ID3DXEffect(iface);

    if manager.is_null() {
        WARN!(b"Invalid argument supplied.\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    if !(*This).manager.is_null() {
        IUnknown_AddRef((*This).manager as *mut IUnknown);
    }
    *manager = (*This).manager as *mut ID3DXEffectStateManager;

    return D3D_OK;
}
unsafe extern "system" fn d3dx_effect_BeginParameterBlock(iface: *mut ID3DXEffect) -> HRESULT {
    let effect = impl_from_ID3DXEffect(iface);

    if !(*effect).current_parameter_block.is_null() {
        WARN!("Parameter block is already started.\n");
        return D3DERR_INVALIDCALL;
    }

    (*effect).current_parameter_block = calloc(
        1,
        core::mem::size_of::<d3dx_parameter_block>(),
    ) as *mut d3dx_parameter_block;
    if (*effect).current_parameter_block.is_null() {
        return E_OUTOFMEMORY;
    }
    memcpy(
        core::ptr::addr_of_mut!((*(*effect).current_parameter_block).magic_string) as *mut core::ffi::c_void,
        core::ptr::addr_of!(parameter_block_magic_string) as *const core::ffi::c_void,
        core::mem::size_of_val(&parameter_block_magic_string),
    );
    (*(*effect).current_parameter_block).effect = effect;

    D3D_OK
}

unsafe extern "system" fn d3dx_effect_EndParameterBlock(iface: *mut ID3DXEffect) -> D3DXHANDLE {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let mut ret: *mut d3dx_parameter_block;
    let mut new_buffer: *mut BYTE;

    if (*effect).current_parameter_block.is_null() {
        WARN!(b"No active parameter block.\n\0".as_ptr() as PCHAR);
        return core::ptr::null_mut();
    }
    ret = (*effect).current_parameter_block;

    new_buffer = realloc((*ret).buffer as *mut core::ffi::c_void, (*ret).offset) as *mut BYTE;
    if !new_buffer.is_null() {
        (*ret).buffer = new_buffer;
    }
    (*ret).size = (*ret).offset;

    (*effect).current_parameter_block = core::ptr::null_mut();
    list_add_tail(
        core::ptr::addr_of_mut!((*effect).parameter_block_list),
        core::ptr::addr_of_mut!((*ret).entry),
    );
    return ret as D3DXHANDLE;
}

unsafe extern "system" fn d3dx_effect_ApplyParameterBlock(iface: *mut ID3DXEffect, parameter_block: D3DXHANDLE) -> HRESULT {
    TRACE!("iface %p, parameter_block %p.\n", iface, parameter_block);
    let block: *mut d3dx_parameter_block = get_valid_parameter_block(parameter_block);
    let mut record: *mut d3dx_recorded_parameter;

    if block.is_null() || (*block).offset == 0 {
        return D3DERR_INVALIDCALL;
    }

    record = (*block).buffer as *mut d3dx_recorded_parameter;
    while (record as *mut u8) < (*block).buffer.add((*block).offset as usize) {
        set_value(
            (*record).param,
            (record.add(1)).cast_const().cast(),
            (*record).bytes,
            param_get_data_and_dirtify((*block).effect, (*record).param, (*record).bytes, (TRUE) as BOOL),
        );
        record = (record as *mut u8).add(get_recorded_parameter_size(record) as usize) as *mut d3dx_recorded_parameter;
    }
    assert!((record as *mut u8) == (*block).buffer.add((*block).offset as usize));
    return D3D_OK;
}

unsafe extern "system" fn d3dx_effect_DeleteParameterBlock(iface: *mut ID3DXEffect, parameter_block: D3DXHANDLE) -> HRESULT {
    let block: *mut d3dx_parameter_block = get_valid_parameter_block(parameter_block);
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let mut b: *mut d3dx_parameter_block;

    if block.is_null() {
        return D3DERR_INVALIDCALL;
    }

    b = ((*effect).parameter_block_list.next as *mut u8)
        .offset(-(core::mem::offset_of!(d3dx_parameter_block, entry) as isize))
        as *mut d3dx_parameter_block;
    while core::ptr::addr_of_mut!((*b).entry)
        != core::ptr::addr_of_mut!((*effect).parameter_block_list)
    {
        if b == block {
            list_remove(core::ptr::addr_of_mut!((*b).entry));
            free_parameter_block(b);
            return D3D_OK;
        }
        b = ((*b).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(d3dx_parameter_block, entry) as isize))
            as *mut d3dx_parameter_block;
    }

    WARN!(b"Block is not found in issued block list, not freeing memory.\n\0".as_ptr() as PCHAR);
    return D3DERR_INVALIDCALL;
}
unsafe extern "C" fn copy_parameter(
    dst_effect: *mut d3dx_effect,
    src_effect: *const d3dx_effect,
    dst: *mut d3dx_parameter,
    src: *const d3dx_parameter,
) -> bool {
    let mut iface: *mut IUnknown = core::ptr::null_mut::<IUnknown>();

    if (*src).flags & PARAMETER_FLAG_SHARED as uint32_t != 0 && !(*dst_effect).pool.is_null() {
        return true;
    }

    match (*src).type_ as c_uint {
        D3DXPT_VOID | D3DXPT_BOOL | D3DXPT_INT | D3DXPT_FLOAT => {
            memcpy((*dst).data, (*src).data, (*src).bytes as size_t);
        }
        D3DXPT_STRING => {
            free(*((*dst).data as *mut *mut c_char) as *mut c_void);
            let slot = (*dst).data as *mut *mut c_char;
            *slot = strdup(*((*src).data as *mut *mut c_char));
            if (*slot).is_null() {
                return false;
            }
        }
        D3DXPT_TEXTURE | D3DXPT_TEXTURE1D | D3DXPT_TEXTURE2D | D3DXPT_TEXTURE3D
        | D3DXPT_TEXTURECUBE | D3DXPT_PIXELSHADER | D3DXPT_VERTEXSHADER => {
            iface = *((*src).data as *mut *mut IUnknown);
            if (*src_effect).device == (*dst_effect).device && !iface.is_null() {
                if !(*((*dst).data as *mut *mut IUnknown)).is_null() {
                    IUnknown_Release(*((*dst).data as *mut *mut IUnknown));
                }
                IUnknown_AddRef(iface);
                *((*dst).data as *mut *mut IUnknown) = iface;
            }
        }
        D3DXPT_SAMPLER | D3DXPT_SAMPLER1D | D3DXPT_SAMPLER2D | D3DXPT_SAMPLER3D
        | D3DXPT_SAMPLERCUBE => {}
        _ => {
            WINE_FIXME!("Unhandled parameter type %#x.\n", (*src).type_ as c_uint);
        }
    }

    true
}

unsafe extern "system" fn d3dx_effect_CloneEffect(iface: *mut ID3DXEffect, device: *mut IDirect3DDevice9, out: *mut *mut ID3DXEffect) -> HRESULT {
    TRACE!("iface %p, device %p, out %p.\n", iface, device, out);
    let src: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let mut dst: *mut d3dx_effect;
    let mut i: core::ffi::c_uint;
    let mut j: core::ffi::c_uint;
    let mut k: core::ffi::c_uint;
    let mut hr: HRESULT;

    if out.is_null() {
        return D3DERR_INVALIDCALL;
    }

    if ((*src).flags & (D3DXFX_NOT_CLONEABLE as DWORD)) != 0 {
        return E_FAIL;
    }

    if device.is_null() {
        return D3DERR_INVALIDCALL;
    }

    dst = calloc(1 as size_t, core::mem::size_of::<d3dx_effect>() as size_t) as *mut d3dx_effect;
    if dst.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3dx9_effect_init_from_binary(
        dst,
        device,
        (*src).source,
        (*src).source_size,
        (*src).flags as core::ffi::c_uint,
        core::ptr::addr_of_mut!((*(*src).pool).ID3DXEffectPool_iface),
        (*src).skip_constants_string,
    );
    if hr < 0 {
        free(dst as *mut core::ffi::c_void);
        return hr;
    }

    i = 0;
    while i < (*src).params.count {
        let src_param: *const d3dx_top_level_parameter = (*src).params.parameters.add(i as usize);
        let dst_param: *mut d3dx_top_level_parameter = (*dst).params.parameters.add(i as usize);

        copy_parameter(dst, src, core::ptr::addr_of_mut!((*dst_param).param), core::ptr::addr_of!((*src_param).param));
        j = 0;
        while j < (*src_param).annotation_count {
            copy_parameter(
                dst,
                src,
                (*dst_param).annotations.add(j as usize),
                (*src_param).annotations.add(j as usize),
            );
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    i = 0;
    while i < (*src).technique_count {
        let src_technique: *const d3dx_technique = (*src).techniques.add(i as usize);
        let dst_technique: *mut d3dx_technique = (*dst).techniques.add(i as usize);

        j = 0;
        while j < (*src_technique).annotation_count {
            copy_parameter(
                dst,
                src,
                (*dst_technique).annotations.add(j as usize),
                (*src_technique).annotations.add(j as usize),
            );
            j = j.wrapping_add(1);
        }

        j = 0;
        while j < (*src_technique).pass_count {
            let src_pass: *const d3dx_pass = (*src_technique).passes.add(j as usize);
            let dst_pass: *mut d3dx_pass = (*dst_technique).passes.add(j as usize);

            k = 0;
            while k < (*src_pass).annotation_count {
                copy_parameter(
                    dst,
                    src,
                    (*dst_pass).annotations.add(k as usize),
                    (*src_pass).annotations.add(k as usize),
                );
                k = k.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    *out = core::ptr::addr_of_mut!((*dst).ID3DXEffect_iface);
    return D3D_OK;
}

unsafe extern "system" fn d3dx_effect_SetRawValue(iface: *mut ID3DXEffect, parameter: D3DXHANDLE, data: *const core::ffi::c_void, byte_offset: UINT, bytes: UINT) -> HRESULT {
    let effect: *mut d3dx_effect = impl_from_ID3DXEffect(iface);
    let param: *mut d3dx_parameter = get_valid_parameter(effect, parameter);

    TRACE!("iface %p, parameter %p, data %p, byte_offset %u, bytes %u.\n", iface, parameter, data, byte_offset, bytes);

    if param.is_null() {
        WARN!("Invalid parameter %p specified.\n", parameter);
        return D3DERR_INVALIDCALL;
    }

    match (*param).class {
        D3DXPC_VECTOR => {
            let mut dst_data: *mut u8;

            if (*param).columns != 4 {
                FIXME!("Vec%u parameters are currently unsupported.\n", (*param).columns);
                return E_NOTIMPL;
            }

            if byte_offset.wrapping_add(bytes) > (*param).bytes {
                FIXME!("Writing adjacent parameters is currently unsupported.\n");
                return E_NOTIMPL;
            }

            dst_data = param_get_data_and_dirtify(
                effect,
                param,
                if byte_offset == 0 { bytes } else { (*param).bytes },
                (TRUE) as BOOL,
            ) as *mut u8;
            memcpy(
                dst_data.offset(byte_offset as isize) as *mut core::ffi::c_void,
                data,
                bytes as usize,
            );
        }

        D3DXPC_MATRIX_ROWS => {
            let mut dst_elem: *mut D3DXMATRIX;
            let mut dst_data: *mut u8;
            let mut i: core::ffi::c_uint;

            if (*param).columns != 4 || (*param).rows != 4 {
                FIXME!("%ux%u matrix parameters are currently unsupported.\n", (*param).rows, (*param).columns);
                return E_NOTIMPL;
            }

            if byte_offset & 0x3f != 0 || bytes & 0x3f != 0 {
                FIXME!("Partial matrix updates are currently unsupported.\n");
                return E_NOTIMPL;
            }

            if byte_offset.wrapping_add(bytes) > (*param).bytes {
                FIXME!("Writing adjacent parameters is currently unsupported.\n");
                return E_NOTIMPL;
            }

            dst_data = param_get_data_and_dirtify(
                effect,
                param,
                if byte_offset == 0 { bytes } else { (*param).bytes },
                (TRUE) as BOOL,
            ) as *mut u8;
            dst_elem = dst_data.offset(byte_offset as isize) as *mut D3DXMATRIX;
            i = 0;
            while (i as usize) < (bytes as usize) / core::mem::size_of::<D3DXMATRIX>() {
                D3DXMatrixTranspose(
                    dst_elem.offset(i as isize),
                    (data as *const D3DXMATRIX).offset(i as isize),
                );
                i = i.wrapping_add(1);
            }
        }

        _ => {
            FIXME!("Unhandled parameter class %s.\n", debug_d3dxparameter_class((*param).class));
            return E_NOTIMPL;
        }
    }

    return D3D_OK;
}
unsafe extern "C" fn impl_from_ID3DXEffectCompiler(iface: *mut ID3DXEffectCompiler) -> *mut ID3DXEffectCompilerImpl {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(ID3DXEffectCompilerImpl, ID3DXEffectCompiler_iface)) as *mut ID3DXEffectCompilerImpl
}

unsafe extern "system" fn ID3DXEffectCompilerImpl_QueryInterface(iface: *mut ID3DXEffectCompiler, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &IID_IUnknown)
        || IsEqualGUID!(riid, &IID_ID3DXEffectCompiler)
    {
        ((*(*iface).lpVtbl).AddRef.unwrap_unchecked())(iface);
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn ID3DXEffectCompilerImpl_AddRef(iface: *mut ID3DXEffectCompiler) -> ULONG {
    let compiler: *mut ID3DXEffectCompilerImpl = impl_from_ID3DXEffectCompiler(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*compiler).ref_) as *mut core::ffi::c_long) as ULONG;
    TRACE!("%p increasing refcount to %lu.\n", iface, refcount);

    return refcount;
}

unsafe extern "system" fn ID3DXEffectCompilerImpl_Release(iface: *mut ID3DXEffectCompiler) -> ULONG {
    let compiler: *mut ID3DXEffectCompilerImpl = impl_from_ID3DXEffectCompiler(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*compiler).ref_)) as ULONG;
    TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);
    if refcount == 0 {
        free(compiler as *mut core::ffi::c_void);
    }
    refcount
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetDesc(
    iface: *mut ID3DXEffectCompiler,
    desc: *mut D3DXEFFECT_DESC,
) -> HRESULT {
    FIXME!("iface %p, desc %p stub!\n", iface, desc);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetParameterDesc(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    desc: *mut D3DXPARAMETER_DESC,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, desc %p stub!\n", iface, parameter, desc);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetTechniqueDesc(
    iface: *mut ID3DXEffectCompiler,
    technique: D3DXHANDLE,
    desc: *mut D3DXTECHNIQUE_DESC,
) -> HRESULT {
    FIXME!("iface %p, technique %p, desc %p stub!\n", iface, technique, desc);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetPassDesc(
    iface: *mut ID3DXEffectCompiler,
    pass: D3DXHANDLE,
    desc: *mut D3DXPASS_DESC,
) -> HRESULT {
    FIXME!("iface %p, pass %p, desc %p stub!\n", iface, pass, desc);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetFunctionDesc(
    iface: *mut ID3DXEffectCompiler,
    shader: D3DXHANDLE,
    desc: *mut D3DXFUNCTION_DESC,
) -> HRESULT {
    FIXME!("iface %p, shader %p, desc %p stub!\n", iface, shader, desc);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetParameter(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    index: UINT,
) -> D3DXHANDLE {
    FIXME!("iface %p, parameter %p, index %u stub!\n", iface, parameter, index);
    (NULL).cast_const().cast()
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetParameterByName(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    name: *const i8,
) -> D3DXHANDLE {
    FIXME!("iface %p, parameter %p, name %s stub!\n", iface, parameter, debugstr_a(name));
    (NULL).cast_const().cast()
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetParameterBySemantic(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    semantic: *const i8,
) -> D3DXHANDLE {
    FIXME!("iface %p, parameter %p, semantic %s stub!\n", iface, parameter, debugstr_a(semantic));
    (NULL).cast_const().cast()
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetParameterElement(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    index: UINT,
) -> D3DXHANDLE {
    FIXME!("iface %p, parameter %p, index %u stub!\n", iface, parameter, index);
    (NULL).cast_const().cast()
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetTechnique(
    iface: *mut ID3DXEffectCompiler,
    index: UINT,
) -> D3DXHANDLE {
    FIXME!("iface %p, index %u stub!\n", iface, index);
    (NULL).cast_const().cast()
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetTechniqueByName(
    iface: *mut ID3DXEffectCompiler,
    name: *const i8,
) -> D3DXHANDLE {
    FIXME!("iface %p, name %s stub!\n", iface, debugstr_a(name));
    (NULL).cast_const().cast()
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetPass(
    iface: *mut ID3DXEffectCompiler,
    technique: D3DXHANDLE,
    index: UINT,
) -> D3DXHANDLE {
    FIXME!("iface %p, technique %p, index %u stub!\n", iface, technique, index);
    (NULL).cast_const().cast()
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetPassByName(
    iface: *mut ID3DXEffectCompiler,
    technique: D3DXHANDLE,
    name: *const i8,
) -> D3DXHANDLE {
    FIXME!("iface %p, technique %p, name %s stub!\n", iface, technique, debugstr_a(name));
    (NULL).cast_const().cast()
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetFunction(
    iface: *mut ID3DXEffectCompiler,
    index: UINT,
) -> D3DXHANDLE {
    FIXME!("iface %p, index %u stub!\n", iface, index);
    (NULL).cast_const().cast()
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetFunctionByName(
    iface: *mut ID3DXEffectCompiler,
    name: *const i8,
) -> D3DXHANDLE {
    FIXME!("iface %p, name %s stub!\n", iface, debugstr_a(name));
    (NULL).cast_const().cast()
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetAnnotation(
    iface: *mut ID3DXEffectCompiler,
    object: D3DXHANDLE,
    index: UINT,
) -> D3DXHANDLE {
    FIXME!("iface %p, object %p, index %u stub!\n", iface, object, index);
    (NULL).cast_const().cast()
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetAnnotationByName(
    iface: *mut ID3DXEffectCompiler,
    object: D3DXHANDLE,
    name: *const i8,
) -> D3DXHANDLE {
    FIXME!("iface %p, object %p, name %s stub!\n", iface, object, debugstr_a(name));
    (NULL).cast_const().cast()
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetValue(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    data: *const core::ffi::c_void,
    bytes: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, data %p, bytes %u stub!\n", iface, parameter, data, bytes);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetValue(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    data: *mut core::ffi::c_void,
    bytes: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, data %p, bytes %u stub!\n", iface, parameter, data, bytes);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetBool(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    b: BOOL,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, b %#x stub!\n", iface, parameter, b);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetBool(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    b: *mut BOOL,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, b %p stub!\n", iface, parameter, b);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetBoolArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    b: *const BOOL,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, b %p, count %u stub!\n", iface, parameter, b, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetBoolArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    b: *mut BOOL,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, b %p, count %u stub!\n", iface, parameter, b, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetInt(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    n: INT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, n %d stub!\n", iface, parameter, n);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetInt(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    n: *mut INT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, n %p stub!\n", iface, parameter, n);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetIntArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    n: *const INT,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, n %p, count %u stub!\n", iface, parameter, n, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetIntArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    n: *mut INT,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, n %p, count %u stub!\n", iface, parameter, n, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetFloat(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    f: f32,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, f %.8e stub!\n", iface, parameter, f as core::ffi::c_double);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetFloat(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    f: *mut f32,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, f %p stub!\n", iface, parameter, f);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetFloatArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    f: *const f32,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, f %p, count %u stub!\n", iface, parameter, f, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetFloatArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    f: *mut f32,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, f %p, count %u stub!\n", iface, parameter, f, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetVector(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    vector: *const D3DXVECTOR4,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, vector %p stub!\n", iface, parameter, vector);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetVector(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    vector: *mut D3DXVECTOR4,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, vector %p stub!\n", iface, parameter, vector);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetVectorArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    vector: *const D3DXVECTOR4,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, vector %p, count %u stub!\n", iface, parameter, vector, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetVectorArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    vector: *mut D3DXVECTOR4,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, vector %p, count %u stub!\n", iface, parameter, vector, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetMatrix(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    matrix: *const D3DXMATRIX,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, matrix %p stub!\n", iface, parameter, matrix);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetMatrix(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    matrix: *mut D3DXMATRIX,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, matrix %p stub!\n", iface, parameter, matrix);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetMatrixArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    matrix: *const D3DXMATRIX,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetMatrixArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    matrix: *mut D3DXMATRIX,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetMatrixPointerArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    matrix: *mut *const D3DXMATRIX,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetMatrixPointerArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    matrix: *mut *mut D3DXMATRIX,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetMatrixTranspose(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    matrix: *const D3DXMATRIX,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, matrix %p stub!\n", iface, parameter, matrix);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetMatrixTranspose(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    matrix: *mut D3DXMATRIX,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, matrix %p stub!\n", iface, parameter, matrix);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetMatrixTransposeArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    matrix: *const D3DXMATRIX,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetMatrixTransposeArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    matrix: *mut D3DXMATRIX,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetMatrixTransposePointerArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    matrix: *mut *const D3DXMATRIX,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetMatrixTransposePointerArray(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    matrix: *mut *mut D3DXMATRIX,
    count: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetString(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    string: *const i8,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, string %s stub!\n", iface, parameter, debugstr_a(string));
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetString(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    string: *mut *const i8,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, string %p stub!\n", iface, parameter, string);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetTexture(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    texture: *mut IDirect3DBaseTexture9,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, texture %p stub!\n", iface, parameter, texture);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetTexture(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    texture: *mut *mut IDirect3DBaseTexture9,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, texture %p stub!\n", iface, parameter, texture);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetPixelShader(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    shader: *mut *mut IDirect3DPixelShader9,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, shader %p stub!\n", iface, parameter, shader);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetVertexShader(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    shader: *mut *mut IDirect3DVertexShader9,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, shader %p stub!\n", iface, parameter, shader);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetArrayRange(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    start: UINT,
    end: UINT,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, start %u, end %u stub!\n", iface, parameter, start, end);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_SetLiteral(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    literal: BOOL,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, literal %#x stub!\n", iface, parameter, literal);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_GetLiteral(
    iface: *mut ID3DXEffectCompiler,
    parameter: D3DXHANDLE,
    literal: *mut BOOL,
) -> HRESULT {
    FIXME!("iface %p, parameter %p, literal %p stub!\n", iface, parameter, literal);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_CompileEffect(
    iface: *mut ID3DXEffectCompiler,
    flags: DWORD,
    effect: *mut *mut ID3DXBuffer,
    error_msgs: *mut *mut ID3DXBuffer,
) -> HRESULT {
    FIXME!("iface %p, flags %#lx, effect %p, error_msgs %p stub!\n", iface, flags, effect, error_msgs);
    E_NOTIMPL
}
unsafe extern "system" fn ID3DXEffectCompilerImpl_CompileShader(
    iface: *mut ID3DXEffectCompiler,
    function: D3DXHANDLE,
    target: *const i8,
    flags: DWORD,
    shader: *mut *mut ID3DXBuffer,
    error_msgs: *mut *mut ID3DXBuffer,
    constant_table: *mut *mut ID3DXConstantTable,
) -> HRESULT {
    FIXME!("iface %p, function %p, target %s, flags %#lx, shader %p, error_msgs %p, constant_table %p stub!\n", iface, function, debugstr_a(target), flags, shader, error_msgs, constant_table);
    E_NOTIMPL
}
unsafe extern "C" fn d3dx_parse_sampler(effect: *mut d3dx_effect, sampler: *mut d3dx_sampler, data: *const core::ffi::c_char, ptr: *mut *const core::ffi::c_char) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut i: UINT;
    (*sampler).state_count = read_u32(ptr) as UINT;
    (*sampler).states = calloc((*sampler).state_count as usize, core::mem::size_of::<d3dx_state>()) as *mut d3dx_state;
    if (*sampler).states.is_null() {
        ERR!(b"Out of memory\n\0".as_ptr() as PCHAR);
        return E_OUTOFMEMORY;
    }
    i = 0;
    let failed = loop {
        if !(i < (*sampler).state_count) {
            break false;
        }
        hr = d3dx_parse_state(effect, (*sampler).states.add(i as usize), data, ptr);
        if hr != D3D_OK {
            WARN!(b"Failed to parse state %u\n\0".as_ptr() as PCHAR, i);
            break true;
        }
        i = i.wrapping_add(1);
    };
    if !failed {
        return D3D_OK;
    }
    i = 0;
    while i < (*sampler).state_count {
        free_state((*sampler).states.add(i as usize));
        i = i.wrapping_add(1);
    }
    free((*sampler).states as *mut core::ffi::c_void);
    (*sampler).states = core::ptr::null_mut();
    hr
}
unsafe extern "C" fn d3dx_parse_value(effect: *mut d3dx_effect, param: *mut d3dx_parameter, value: *mut core::ffi::c_void, data: *const core::ffi::c_char, ptr: *mut *const core::ffi::c_char) -> HRESULT {
    let mut i: core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;
    let mut old_size: UINT = 0;

    if (*param).element_count != 0 {
        (*param).data = value;

        i = 0;
        while i < (*param).element_count {
            let member: *mut d3dx_parameter = (*param).members.offset(i as isize);

            hr = d3dx_parse_value(
                effect,
                member,
                if !value.is_null() {
                    (value as *mut core::ffi::c_char).offset(old_size as isize) as *mut core::ffi::c_void
                } else {
                    core::ptr::null_mut()
                },
                data,
                ptr,
            );
            if hr != D3D_OK {
                WARN!(b"Failed to parse value %u\n\0".as_ptr() as PCHAR, i);
                return hr;
            }

            old_size = old_size.wrapping_add((*member).bytes as UINT);
            i = i.wrapping_add(1);
        }

        return D3D_OK;
    }

    match (*param).class as core::ffi::c_uint {
        D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_MATRIX_ROWS | D3DXPC_MATRIX_COLUMNS => {
            (*param).data = value;
        }

        D3DXPC_STRUCT => {
            (*param).data = value;

            i = 0;
            while i < (*param).member_count {
                let member: *mut d3dx_parameter = (*param).members.offset(i as isize);

                hr = d3dx_parse_value(
                    effect,
                    member,
                    (value as *mut core::ffi::c_char).offset(old_size as isize) as *mut core::ffi::c_void,
                    data,
                    ptr,
                );
                if hr != D3D_OK {
                    WARN!(b"Failed to parse value %u\n\0".as_ptr() as PCHAR, i);
                    return hr;
                }

                old_size = old_size.wrapping_add((*member).bytes as UINT);
                i = i.wrapping_add(1);
            }
        }

        D3DXPC_OBJECT => match (*param).type_ as core::ffi::c_uint {
            D3DXPT_STRING | D3DXPT_TEXTURE | D3DXPT_TEXTURE1D | D3DXPT_TEXTURE2D
            | D3DXPT_TEXTURE3D | D3DXPT_TEXTURECUBE | D3DXPT_PIXELSHADER | D3DXPT_VERTEXSHADER => {
                (*param).object_id = read_u32(ptr) as core::ffi::c_uint;

                if (*param).object_id >= (*effect).object_count {
                    WARN!(
                        b"Object index out of bounds: index %u >= object count %u.\n\0".as_ptr() as PCHAR,
                        (*param).object_id,
                        (*effect).object_count,
                    );
                    return D3DXERR_INVALIDDATA;
                }
                (*(*effect).objects.offset((*param).object_id as isize)).param = param;
                (*param).data = value;
            }

            D3DXPT_SAMPLER | D3DXPT_SAMPLER1D | D3DXPT_SAMPLER2D | D3DXPT_SAMPLER3D
            | D3DXPT_SAMPLERCUBE => {
                let mut sampler: *mut d3dx_sampler = core::ptr::null_mut();

                sampler = calloc(
                    1 as size_t,
                    core::mem::size_of::<d3dx_sampler>() as size_t,
                ) as *mut d3dx_sampler;
                if sampler.is_null() {
                    return E_OUTOFMEMORY;
                }

                hr = d3dx_parse_sampler(effect, sampler, data, ptr);
                if hr != D3D_OK {
                    free(sampler as *mut core::ffi::c_void);
                    WARN!(b"Failed to parse sampler\n\0".as_ptr() as PCHAR);
                    return hr;
                }

                (*param).data = sampler as *mut core::ffi::c_void;
            }

            _ => {
                FIXME!(
                    b"Unhandled type %s\n\0".as_ptr() as PCHAR,
                    debug_d3dxparameter_type((*param).type_),
                );
            }
        },

        _ => {
            FIXME!(
                b"Unhandled class %s\n\0".as_ptr() as PCHAR,
                debug_d3dxparameter_class((*param).class),
            );
        }
    }

    D3D_OK
}
unsafe extern "C" fn d3dx_parse_init_value(effect: *mut d3dx_effect, param: *mut d3dx_parameter, data: *const core::ffi::c_char, mut ptr: *const core::ffi::c_char) -> HRESULT {
    let size: UINT = (*param).bytes as UINT;
    let mut hr: HRESULT;
    let mut value: *mut core::ffi::c_void = core::ptr::null_mut();

    if size != 0 {
        value = calloc(1 as size_t, size as size_t);
        if value.is_null() {
            ERR!(b"Failed to allocate data memory.\n\0".as_ptr() as *const core::ffi::c_char);
            return E_OUTOFMEMORY;
        }

        match (*param).class as core::ffi::c_uint {
            D3DXPC_OBJECT => {}
            D3DXPC_SCALAR | D3DXPC_VECTOR | D3DXPC_MATRIX_ROWS | D3DXPC_MATRIX_COLUMNS | D3DXPC_STRUCT => {
                TRACE!(b"Data: %s.\n\0".as_ptr() as *const core::ffi::c_char, debugstr_an(ptr, size as core::ffi::c_int));
                memcpy(value, ptr as *const core::ffi::c_void, size as size_t);
            }
            _ => {
                FIXME!(b"Unhandled class %s\n\0".as_ptr() as *const core::ffi::c_char, debug_d3dxparameter_class((*param).class));
            }
        }
    }

    hr = d3dx_parse_value(effect, param, value, data, &raw mut ptr);
    if hr != D3D_OK {
        WARN!(b"Failed to parse value\n\0".as_ptr() as *const core::ffi::c_char);
        free(value);
        return hr;
    }

    return D3D_OK;
}
unsafe extern "C" fn d3dx9_parse_name(name: *mut *mut core::ffi::c_char, mut ptr: *const core::ffi::c_char) -> HRESULT {
    let size: core::ffi::c_uint = read_u32(&mut ptr);

    if size == 0 {
        return D3D_OK;
    }

    *name = malloc(size as usize) as *mut core::ffi::c_char;
    if (*name).is_null() {
        ERR!(b"Failed to allocate name memory.\n\0".as_ptr() as PCHAR);
        return E_OUTOFMEMORY;
    }

    memcpy(*name as *mut core::ffi::c_void, ptr as *const core::ffi::c_void, size as usize);

    D3D_OK
}
unsafe extern "C" fn d3dx9_copy_data(effect: *mut d3dx_effect, object_id: core::ffi::c_uint, ptr: *mut *const core::ffi::c_char) -> HRESULT {
    let object: *mut d3dx_object = (*effect).objects.offset(object_id as isize);

    if (*object).size != 0 || !(*object).data.is_null() {
        if object_id != 0 {
            FIXME!(b"Overwriting object id %u!\n\0".as_ptr() as *const core::ffi::c_char, object_id);
        } else {
            TRACE!(b"Overwriting object id 0.\n\0".as_ptr() as *const core::ffi::c_char);
        }

        free((*object).data);
        (*object).data = core::ptr::null_mut();
    }

    (*object).size = read_u32(ptr) as core::ffi::c_uint;

    TRACE!(
        b"Data size: %#x.\n\0".as_ptr() as *const core::ffi::c_char,
        (*object).size,
    );

    if (*object).size == 0 {
        return D3D_OK;
    }

    (*object).data = malloc((*object).size as usize) as *mut core::ffi::c_void;
    if (*object).data.is_null() {
        ERR!(b"Failed to allocate object memory.\n\0".as_ptr() as *const core::ffi::c_char);
        return E_OUTOFMEMORY;
    }

    TRACE!(
        b"Data: %s.\n\0".as_ptr() as *const core::ffi::c_char,
        debugstr_an(*ptr, (*object).size as core::ffi::c_int),
    );

    memcpy(
        (*object).data,
        *ptr as *const core::ffi::c_void,
        (*object).size as usize,
    );

    *ptr = (*ptr).offset(
        ((*object).size.wrapping_add(3) & !3) as isize,
    );

    return D3D_OK;
}
unsafe extern "C" fn param_set_magic_number(param: *mut d3dx_parameter) {
    memcpy(
        core::ptr::addr_of_mut!((*param).magic_string) as *mut core::ffi::c_void,
        core::ptr::addr_of!(parameter_magic_string) as *const core::ffi::c_void,
        core::mem::size_of::<[core::ffi::c_char; 4]>(),
    );
}
unsafe extern "C" fn add_param_to_tree(effect: *mut d3dx_effect, param: *mut d3dx_parameter, parent: *mut d3dx_parameter, separator: ::core::ffi::c_char, element: ::core::ffi::c_uint) {
    let parent_name: *const ::core::ffi::c_char = if !parent.is_null() {
        (*parent).full_name
    } else {
        core::ptr::null_mut()
    };
    let mut i: ::core::ffi::c_uint = 0;

    TRACE!("Adding parameter %p (%s - parent %p, element %u) to the rbtree.\n", param, debugstr_a((*param).name), parent, element);

    if !parent_name.is_null() {
        let parent_name_len: ::core::ffi::c_uint = strlen(parent_name) as ::core::ffi::c_uint;
        let mut name_len: ::core::ffi::c_uint = strlen((*param).name) as ::core::ffi::c_uint;
        let part_str_len: ::core::ffi::c_uint;
        let len: ::core::ffi::c_uint;
        let mut part_str: [::core::ffi::c_char; 16] = [0; 16];

        if separator as ::core::ffi::c_int == '[' as ::core::ffi::c_int {
            sprintf(part_str.as_mut_ptr(), b"[%u]\0".as_ptr() as *const ::core::ffi::c_char, element);
            part_str_len = strlen(part_str.as_ptr()) as ::core::ffi::c_uint;
            name_len = 0;
        } else {
            part_str[0 as usize] = separator;
            part_str[1 as usize] = 0 as ::core::ffi::c_char;
            part_str_len = 1;
        }
        len = parent_name_len
            .wrapping_add(part_str_len)
            .wrapping_add(name_len)
            .wrapping_add(1);

        (*param).full_name = malloc(len as usize) as *mut ::core::ffi::c_char;
        if (*param).full_name.is_null() {
            ERR!("Out of memory.\n");
            return;
        }

        memcpy((*param).full_name as *mut ::core::ffi::c_void, parent_name as *const ::core::ffi::c_void, parent_name_len as usize);
        memcpy(
            (*param).full_name.add(parent_name_len as usize) as *mut ::core::ffi::c_void,
            part_str.as_ptr() as *const ::core::ffi::c_void,
            part_str_len as usize,
        );
        memcpy(
            (*param).full_name.add(parent_name_len as usize + part_str_len as usize) as *mut ::core::ffi::c_void,
            (*param).name as *const ::core::ffi::c_void,
            name_len as usize,
        );
        *(*param).full_name.add(len.wrapping_sub(1) as usize) = 0 as ::core::ffi::c_char;
    } else {
        (*param).full_name = strdup((*param).name);
        if (*param).full_name.is_null() {
            ERR!("Out of memory.\n");
            return;
        }
    }

    wine_rb_put(
        core::ptr::addr_of_mut!((*effect).params.tree),
        (*param).full_name as *const ::core::ffi::c_void,
        core::ptr::addr_of_mut!((*param).rb_entry),
    );

    if is_top_level_parameter(param) != 0 {
        i = 0;
        while i < (*(*param).top_level_param).annotation_count {
            add_param_to_tree(
                effect,
                (*(*param).top_level_param).annotations.offset(i as isize),
                param,
                '@' as ::core::ffi::c_char,
                0,
            );
            i = i.wrapping_add(1);
        }
    }

    if (*param).element_count != 0 {
        i = 0;
        while i < (*param).element_count {
            add_param_to_tree(
                effect,
                (*param).members.offset(i as isize),
                param,
                '[' as ::core::ffi::c_char,
                i,
            );
            i = i.wrapping_add(1);
        }
    } else {
        i = 0;
        while i < (*param).member_count {
            add_param_to_tree(
                effect,
                (*param).members.offset(i as isize),
                param,
                '.' as ::core::ffi::c_char,
                0,
            );
            i = i.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn d3dx_parse_effect_typedef(
    effect: *mut d3dx_effect,
    param: *mut d3dx_parameter,
    data: *const core::ffi::c_char,
    ptr: *mut *const core::ffi::c_char,
    parent: *mut d3dx_parameter,
    flags: UINT,
) -> HRESULT {
    let mut offset: uint32_t = 0;
    let mut hr: HRESULT = 0;
    let mut i: UINT = 0;
    (*param).flags = flags as uint32_t;

    'err_out: {
        if parent.is_null() {
            (*param).type_ = read_u32(ptr) as D3DXPARAMETER_TYPE;
            (*param).class = read_u32(ptr) as D3DXPARAMETER_CLASS;

            offset = read_u32(ptr);
            hr = d3dx9_parse_name(&raw mut (*param).name, data.offset(offset as isize));
            if hr != D3D_OK {
                WARN!(b"Failed to parse name\n\0".as_ptr() as PCHAR);
                break 'err_out;
            }

            offset = read_u32(ptr);
            hr = d3dx9_parse_name(&raw mut (*param).semantic, data.offset(offset as isize));
            if hr != D3D_OK {
                WARN!(b"Failed to parse semantic\n\0".as_ptr() as PCHAR);
                break 'err_out;
            }

            (*param).element_count = read_u32(ptr) as UINT;

            match (*param).class as UINT {
                D3DXPC_VECTOR => {
                    (*param).columns = read_u32(ptr) as UINT;
                    (*param).rows = read_u32(ptr) as UINT;
                    (*param).bytes = (4 as UINT)
                        .wrapping_mul((*param).rows)
                        .wrapping_mul((*param).columns);
                }
                D3DXPC_SCALAR | D3DXPC_MATRIX_ROWS | D3DXPC_MATRIX_COLUMNS => {
                    (*param).rows = read_u32(ptr) as UINT;
                    (*param).columns = read_u32(ptr) as UINT;
                    (*param).bytes = (4 as UINT)
                        .wrapping_mul((*param).rows)
                        .wrapping_mul((*param).columns);
                }
                D3DXPC_STRUCT => {
                    (*param).member_count = read_u32(ptr) as UINT;
                }
                D3DXPC_OBJECT => match (*param).type_ as UINT {
                    D3DXPT_STRING
                    | D3DXPT_PIXELSHADER
                    | D3DXPT_VERTEXSHADER
                    | D3DXPT_TEXTURE
                    | D3DXPT_TEXTURE1D
                    | D3DXPT_TEXTURE2D
                    | D3DXPT_TEXTURE3D
                    | D3DXPT_TEXTURECUBE => {
                        (*param).bytes = core::mem::size_of::<*mut core::ffi::c_void>() as UINT;
                    }
                    D3DXPT_SAMPLER
                    | D3DXPT_SAMPLER1D
                    | D3DXPT_SAMPLER2D
                    | D3DXPT_SAMPLER3D
                    | D3DXPT_SAMPLERCUBE => {
                        (*param).bytes = 0 as UINT;
                    }
                    _ => {
                        FIXME!(
                            b"Unhandled type %s.\n\0".as_ptr() as PCHAR,
                            debug_d3dxparameter_type((*param).type_),
                        );
                    }
                },
                _ => {
                    FIXME!(
                        b"Unhandled class %s.\n\0".as_ptr() as PCHAR,
                        debug_d3dxparameter_class((*param).class),
                    );
                }
            }
        } else {
            (*param).type_ = (*parent).type_;
            (*param).class = (*parent).class;
            (*param).name = (*parent).name;
            (*param).semantic = (*parent).semantic;
            (*param).element_count = 0 as UINT;
            (*param).member_count = (*parent).member_count;
            (*param).bytes = (*parent).bytes;
            (*param).rows = (*parent).rows;
            (*param).columns = (*parent).columns;
        }

        if (*param).element_count != 0 {
            let mut param_bytes: UINT = 0 as UINT;
            let save_ptr: *const core::ffi::c_char = *ptr;

            (*param).members = calloc(
                (*param).element_count as size_t,
                core::mem::size_of::<d3dx_parameter>() as size_t,
            ) as *mut d3dx_parameter;
            if (*param).members.is_null() {
                ERR!(b"Out of memory\n\0".as_ptr() as PCHAR);
                hr = E_OUTOFMEMORY;
                break 'err_out;
            }

            i = 0 as UINT;
            while i < (*param).element_count {
                *ptr = save_ptr;

                param_set_magic_number((*param).members.offset(i as isize));
                hr = d3dx_parse_effect_typedef(
                    effect,
                    (*param).members.offset(i as isize),
                    data,
                    ptr,
                    param,
                    flags,
                );
                if hr != D3D_OK {
                    WARN!(b"Failed to parse member %u\n\0".as_ptr() as PCHAR);
                    break 'err_out;
                }

                param_bytes = param_bytes.wrapping_add((*(*param).members.offset(i as isize)).bytes);
                i = i.wrapping_add(1);
            }

            (*param).bytes = param_bytes;
        } else if (*param).member_count != 0 {
            (*param).members = calloc(
                (*param).member_count as size_t,
                core::mem::size_of::<d3dx_parameter>() as size_t,
            ) as *mut d3dx_parameter;
            if (*param).members.is_null() {
                ERR!(b"Out of memory\n\0".as_ptr() as PCHAR);
                hr = E_OUTOFMEMORY;
                break 'err_out;
            }

            i = 0 as UINT;
            while i < (*param).member_count {
                param_set_magic_number((*param).members.offset(i as isize));
                hr = d3dx_parse_effect_typedef(
                    effect,
                    (*param).members.offset(i as isize),
                    data,
                    ptr,
                    core::ptr::null_mut(),
                    flags,
                );
                if hr != D3D_OK {
                    WARN!(b"Failed to parse member %u\n\0".as_ptr() as PCHAR);
                    break 'err_out;
                }

                (*param).bytes = (*param)
                    .bytes
                    .wrapping_add((*(*param).members.offset(i as isize)).bytes);
                i = i.wrapping_add(1);
            }
        }

        return D3D_OK;
    }

    if !(*param).members.is_null() {
        let count: UINT = if (*param).element_count != 0 {
            (*param).element_count
        } else {
            (*param).member_count
        };

        i = 0 as UINT;
        while i < count {
            free_parameter(
                (*param).members.offset(i as isize),
                ((*param).element_count != (0 as UINT)) as BOOL,
                TRUE as BOOL,
            );
            i = i.wrapping_add(1);
        }
        free((*param).members as *mut core::ffi::c_void);
        (*param).members = core::ptr::null_mut();
    }

    if parent.is_null() {
        free((*param).name as *mut core::ffi::c_void);
        free((*param).semantic as *mut core::ffi::c_void);
    }
    (*param).name = core::ptr::null_mut();
    (*param).semantic = core::ptr::null_mut();

    hr
}
unsafe extern "C" fn d3dx_parse_effect_annotation(effect: *mut d3dx_effect, anno: *mut d3dx_parameter, data: *const core::ffi::c_char, ptr: *mut *const core::ffi::c_char) -> HRESULT {
    let mut ptr2: *const core::ffi::c_char;
    let mut offset: u32;
    let mut hr: HRESULT;

    (*anno).flags = D3DX_PARAMETER_ANNOTATION;

    offset = read_u32(ptr);

    ptr2 = data.add(offset as usize);
    hr = d3dx_parse_effect_typedef(effect, anno, data, &raw mut ptr2, core::ptr::null_mut(), D3DX_PARAMETER_ANNOTATION);
    if hr != D3D_OK {
        WARN!("Failed to parse type definition.\n");
        return hr;
    }

    offset = read_u32(ptr);

    hr = d3dx_parse_init_value(effect, anno, data, data.add(offset as usize));
    if hr != D3D_OK {
        WARN!("Failed to parse value.\n");
        return hr;
    }

    return D3D_OK;
}
unsafe extern "C" fn d3dx_parse_state(
    effect: *mut d3dx_effect,
    state: *mut d3dx_state,
    data: *const core::ffi::c_char,
    ptr: *mut *const core::ffi::c_char,
) -> HRESULT {
    let param: *mut d3dx_parameter = &raw mut (*state).parameter;
    let mut state_class: STATE_CLASS;
    let mut ptr2: *const core::ffi::c_char;
    let mut offset: u32;
    let mut new_data: *mut core::ffi::c_void;
    let mut hr: HRESULT = 0;

    (*state).type_ = ST_CONSTANT;

    (*state).operation = read_u32(ptr);
    if (*state).operation as usize >= (ARRAY_SIZE!(state_table) as usize) {
        WARN!(b"Unknown state operation %u.\n\0".as_ptr() as PCHAR, (*state).operation);
        return D3DERR_INVALIDCALL;
    }

    (*state).index = read_u32(ptr);

    offset = read_u32(ptr);
    ptr2 = data.offset(offset as isize);
    hr = d3dx_parse_effect_typedef(
        effect,
        param,
        data,
        &raw mut ptr2,
        core::ptr::null_mut(),
        0,
    );
    'err_out: {
        if hr != D3D_OK {
            WARN!(b"Failed to parse type definition\n\0".as_ptr() as PCHAR);
            break 'err_out;
        }

        offset = read_u32(ptr);
        hr = d3dx_parse_init_value(effect, param, data, data.offset(offset as isize));
        if hr != D3D_OK {
            WARN!(b"Failed to parse value\n\0".as_ptr() as PCHAR);
            break 'err_out;
        }

        state_class = state_table[(*state).operation as usize].class;
        if (state_class == (SC_VERTEXSHADER as STATE_CLASS)
            || state_class == (SC_PIXELSHADER as STATE_CLASS)
            || state_class == (SC_TEXTURE as STATE_CLASS))
            && ((*param).bytes as usize) < core::mem::size_of::<*mut core::ffi::c_void>()
        {
            if (*param).type_ != D3DXPT_INT
                || *((*param).data as *const u32) != 0
            {
                FIXME!(
                    b"Unexpected parameter for object, param->type %#x, param->class %#x, *param->data %#x.\n\0"
                        .as_ptr() as PCHAR,
                    (*param).type_ as u32,
                    (*param).class as u32,
                    *((*param).data as *const u32),
                );
                hr = D3DXERR_INVALIDDATA;
                break 'err_out;
            }

            new_data = realloc(
                (*param).data,
                core::mem::size_of::<*mut core::ffi::c_void>(),
            );
            if new_data.is_null() {
                ERR!(b"Out of memory.\n\0".as_ptr() as PCHAR);
                hr = E_OUTOFMEMORY;
                break 'err_out;
            }
            memset(
                new_data,
                0,
                core::mem::size_of::<*mut core::ffi::c_void>(),
            );
            (*param).data = new_data;
            (*param).bytes = core::mem::size_of::<*mut core::ffi::c_void>() as u32;
        }

        return D3D_OK;
    }

    free_parameter(param, (FALSE) as BOOL, (FALSE) as BOOL);

    return hr;
}
unsafe extern "C" fn d3dx_parse_effect_parameter(effect: *mut d3dx_effect, param: *mut d3dx_top_level_parameter, data: *const core::ffi::c_char, ptr: *mut *const core::ffi::c_char) -> HRESULT {
    let mut ptr2: *const core::ffi::c_char = core::ptr::null();
    let mut offset: u32;
    let mut i: u32;
    let mut hr: HRESULT = 0;

    offset = read_u32(ptr);
    ptr2 = data.add(offset as usize);

    offset = read_u32(ptr);

    (*param).param.flags = read_u32(ptr);

    (*param).annotation_count = read_u32(ptr);

    hr = d3dx_parse_effect_typedef(
        effect,
        &raw mut (*param).param,
        data,
        &raw mut ptr2,
        core::ptr::null_mut(),
        (*param).param.flags as UINT,
    );
    if hr != D3D_OK {
        WARN!(b"Failed to parse type definition.\n\0".as_ptr() as *const core::ffi::c_char);
        return hr;
    }

    hr = d3dx_parse_init_value(effect, &raw mut (*param).param, data, data.add(offset as usize));
    if hr != D3D_OK {
        WARN!(b"Failed to parse value.\n\0".as_ptr() as *const core::ffi::c_char);
        return hr;
    }

    if (*param).annotation_count != 0 {
        'err_out: {
            (*param).annotations = calloc(
                (*param).annotation_count as usize,
                core::mem::size_of::<d3dx_parameter>(),
            ) as *mut d3dx_parameter;
            if (*param).annotations.is_null() {
                ERR!(b"Out of memory.\n\0".as_ptr() as *const core::ffi::c_char);
                hr = E_OUTOFMEMORY;
                break 'err_out;
            }

            i = 0;
            while i < (*param).annotation_count {
                param_set_magic_number((*param).annotations.add(i as usize));
                hr = d3dx_parse_effect_annotation(effect, (*param).annotations.add(i as usize), data, ptr);
                if hr != D3D_OK {
                    WARN!(b"Failed to parse annotation.\n\0".as_ptr() as *const core::ffi::c_char);
                    break 'err_out;
                }
                i = i.wrapping_add(1);
            }

            return D3D_OK;
        }

        if !(*param).annotations.is_null() {
            i = 0;
            while i < (*param).annotation_count {
                free_parameter(
                    (*param).annotations.add(i as usize),
                    (FALSE) as BOOL,
                    (FALSE) as BOOL,
                );
                i = i.wrapping_add(1);
            }
            free((*param).annotations as *mut core::ffi::c_void);
            (*param).annotations = core::ptr::null_mut();
        }

        return hr;
    }

    return D3D_OK;
}
unsafe extern "C" fn d3dx_parse_effect_pass(
    effect: *mut d3dx_effect,
    pass: *mut d3dx_pass,
    data: *const core::ffi::c_char,
    ptr: *mut *const core::ffi::c_char,
) -> HRESULT {
    let mut states: *mut d3dx_state = core::ptr::null_mut();
    let mut name: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut i: core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    let offset: u32 = read_u32(ptr);
    hr = d3dx9_parse_name(core::ptr::addr_of_mut!(name), data.offset(offset as isize));
    'err_out: {
        if hr != D3D_OK {
            WARN!(b"Failed to parse name.\n\0".as_ptr() as PCHAR);
            break 'err_out;
        }

        (*pass).annotation_count = read_u32(ptr);
        (*pass).state_count = read_u32(ptr);

        if (*pass).annotation_count != 0 {
            (*pass).annotations = calloc(
                (*pass).annotation_count as usize,
                core::mem::size_of::<d3dx_parameter>(),
            ) as *mut d3dx_parameter;
            if (*pass).annotations.is_null() {
                ERR!(b"Out of memory\n\0".as_ptr() as PCHAR);
                hr = E_OUTOFMEMORY;
                break 'err_out;
            }

            i = 0;
            while i < (*pass).annotation_count {
                param_set_magic_number((*pass).annotations.add(i as usize));
                hr = d3dx_parse_effect_annotation(
                    effect,
                    (*pass).annotations.add(i as usize),
                    data,
                    ptr,
                );
                if hr != D3D_OK {
                    WARN!(b"Failed to parse annotation %u\n\0".as_ptr() as PCHAR, i);
                    break 'err_out;
                }
                i = i.wrapping_add(1);
            }
        }

        if (*pass).state_count != 0 {
            states = calloc(
                (*pass).state_count as usize,
                core::mem::size_of::<d3dx_state>(),
            ) as *mut d3dx_state;
            if states.is_null() {
                ERR!(b"Out of memory\n\0".as_ptr() as PCHAR);
                hr = E_OUTOFMEMORY;
                break 'err_out;
            }

            i = 0;
            while i < (*pass).state_count {
                hr = d3dx_parse_state(effect, states.add(i as usize), data, ptr);
                if hr != D3D_OK {
                    WARN!(b"Failed to parse annotation %u\n\0".as_ptr() as PCHAR, i);
                    break 'err_out;
                }
                i = i.wrapping_add(1);
            }
        }

        (*pass).name = name;
        (*pass).states = states;

        return D3D_OK;
    }

    if !(*pass).annotations.is_null() {
        i = 0;
        while i < (*pass).annotation_count {
            free_parameter(
                (*pass).annotations.add(i as usize),
                (FALSE) as BOOL,
                (FALSE) as BOOL,
            );
            i = i.wrapping_add(1);
        }
        free((*pass).annotations as *mut core::ffi::c_void);
        (*pass).annotations = core::ptr::null_mut();
    }

    if !states.is_null() {
        i = 0;
        while i < (*pass).state_count {
            free_state(states.add(i as usize));
            i = i.wrapping_add(1);
        }
        free(states as *mut core::ffi::c_void);
    }

    free(name as *mut core::ffi::c_void);

    return hr;
}
unsafe extern "C" fn d3dx_parse_effect_technique(effect: *mut d3dx_effect, technique: *mut d3dx_technique, data: *const core::ffi::c_char, ptr: *mut *const core::ffi::c_char) -> HRESULT {
    let mut name: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut offset: u32;
    let mut i: u32;
    let mut hr: HRESULT;
    offset = read_u32(ptr);
    TRACE!("Technique name offset: %#x.\n", offset);
    hr = d3dx9_parse_name(&mut name, data.offset(offset as isize));
    'err_out: {
        if hr != D3D_OK {
            WARN!("Failed to parse name\n");
            break 'err_out;
        }

        (*technique).annotation_count = read_u32(ptr);
        TRACE!("Annotation count: %u.\n", (*technique).annotation_count);

        (*technique).pass_count = read_u32(ptr);
        TRACE!("Pass count: %u.\n", (*technique).pass_count);

        if (*technique).annotation_count != 0 {
            (*technique).annotations = calloc(
                (*technique).annotation_count as size_t,
                core::mem::size_of::<d3dx_parameter>() as size_t,
            ) as *mut d3dx_parameter;
            if (*technique).annotations.is_null() {
                ERR!("Out of memory\n");
                hr = E_OUTOFMEMORY;
                break 'err_out;
            }

            i = 0;
            while i < (*technique).annotation_count {
                param_set_magic_number((*technique).annotations.add(i as usize));
                hr = d3dx_parse_effect_annotation(effect, (*technique).annotations.add(i as usize), data, ptr);
                if hr != D3D_OK {
                    WARN!("Failed to parse annotation %u\n", i);
                    break 'err_out;
                }
                i = i.wrapping_add(1);
            }
        }

        if (*technique).pass_count != 0 {
            (*technique).passes = calloc(
                (*technique).pass_count as size_t,
                core::mem::size_of::<d3dx_pass>() as size_t,
            ) as *mut d3dx_pass;
            if (*technique).passes.is_null() {
                ERR!("Out of memory\n");
                hr = E_OUTOFMEMORY;
                break 'err_out;
            }

            i = 0;
            while i < (*technique).pass_count {
                hr = d3dx_parse_effect_pass(effect, (*technique).passes.add(i as usize), data, ptr);
                if hr != D3D_OK {
                    WARN!("Failed to parse pass %u\n", i);
                    break 'err_out;
                }
                i = i.wrapping_add(1);
            }
        }

        (*technique).name = name;

        return D3D_OK;
    }

    if !(*technique).passes.is_null() {
        i = 0;
        while i < (*technique).pass_count {
            free_pass((*technique).passes.add(i as usize));
            i = i.wrapping_add(1);
        }
        free((*technique).passes as *mut core::ffi::c_void);
        (*technique).passes = core::ptr::null_mut();
    }

    if !(*technique).annotations.is_null() {
        i = 0;
        while i < (*technique).annotation_count {
            free_parameter(
                (*technique).annotations.add(i as usize),
                (FALSE) as BOOL,
                (FALSE) as BOOL,
            );
            i = i.wrapping_add(1);
        }
        free((*technique).annotations as *mut core::ffi::c_void);
        (*technique).annotations = core::ptr::null_mut();
    }

    free(name as *mut core::ffi::c_void);

    hr
}
unsafe extern "C" fn d3dx9_create_object(effect: *mut d3dx_effect, object: *mut d3dx_object) -> HRESULT {
    let param: *mut d3dx_parameter = (*object).param;
    let device: *mut IDirect3DDevice9 = (*effect).device as *mut IDirect3DDevice9;
    let mut hr: HRESULT = 0;

    if !(*((*param).data as *mut *mut core::ffi::c_char)).is_null() {
        ERR!(b"Parameter data already allocated.\n\0".as_ptr() as PCHAR);
    }

    match (*param).type_ as core::ffi::c_uint {
        D3DXPT_STRING => {
            *((*param).data as *mut *mut core::ffi::c_char) =
                malloc((*object).size as size_t) as *mut core::ffi::c_char;
            if (*((*param).data as *mut *mut core::ffi::c_char)).is_null() {
                ERR!(b"Out of memory.\n\0".as_ptr() as PCHAR);
                return E_OUTOFMEMORY;
            }
            memcpy(
                *((*param).data as *mut *mut core::ffi::c_char) as *mut core::ffi::c_void,
                (*object).data,
                (*object).size as size_t,
            );
        }
        D3DXPT_VERTEXSHADER => {
            hr = IDirect3DDevice9_CreateVertexShader(
                device,
                (*object).data as *const DWORD,
                (*param).data as *mut *mut IDirect3DVertexShader9,
            );
            if hr < 0 {
                WARN!(b"Failed to create vertex shader.\n\0".as_ptr() as PCHAR);
                (*object).creation_failed = (TRUE as i32);
            }
        }
        D3DXPT_PIXELSHADER => {
            hr = IDirect3DDevice9_CreatePixelShader(
                device,
                (*object).data as *const DWORD,
                (*param).data as *mut *mut IDirect3DPixelShader9,
            );
            if hr < 0 {
                WARN!(b"Failed to create pixel shader.\n\0".as_ptr() as PCHAR);
                (*object).creation_failed = (TRUE as i32);
            }
        }
        _ => {}
    }

    D3D_OK
}
unsafe extern "C" fn d3dx_parse_array_selector(
    effect: *mut d3dx_effect,
    state: *mut d3dx_state,
    skip_constants: *mut *const core::ffi::c_char,
    skip_constants_count: u32,
) -> HRESULT {
    let mut param: *mut d3dx_parameter = core::ptr::addr_of_mut!((*state).parameter);
    TRACE!("Parsing array entry selection state for parameter %p.\n", param);
    let mut object: *mut d3dx_object = (*effect).objects.add((*param).object_id as usize);
    let mut ptr: *mut core::ffi::c_char = (*object).data as *mut core::ffi::c_char;
    let mut string_size: u32;
    let mut ret: HRESULT;

    string_size = *(ptr as *mut u32);
    (*state).referenced_param = get_parameter_by_name(
        core::ptr::addr_of_mut!((*effect).params),
        core::ptr::null_mut(),
        ptr.offset(4 as isize),
    );
    if (*state).referenced_param.is_null() {
        FIXME!("Referenced parameter %s not found.\n", ptr.offset(4 as isize));
        return D3DXERR_INVALIDDATA;
    }
    TRACE!("Mapping to parameter %s.\n", debugstr_a((*(*state).referenced_param).name));

    if string_size % core::mem::size_of::<u32>() as u32 != 0 {
        FIXME!("Unaligned string_size %u.\n", string_size);
    }

    ret = d3dx_create_param_eval(
        core::ptr::addr_of_mut!((*effect).params),
        (ptr.offset(string_size as isize) as *mut u32).offset(1 as isize)
            as *mut core::ffi::c_void,
        (*object).size - (string_size + core::mem::size_of::<u32>() as u32),
        D3DXPT_INT,
        core::ptr::addr_of_mut!((*param).param_eval),
        get_version_counter_ptr(effect),
        core::ptr::null_mut(),
        0,
    );
    if ret < 0 {
        return ret;
    }
    ret = D3D_OK;
    param = (*state).referenced_param;
    if (*param).type_ == D3DXPT_VERTEXSHADER || (*param).type_ == D3DXPT_PIXELSHADER {
        let mut i: u32;
        i = 0;
        while i < (*param).element_count {
            if (*(*param).members.add(i as usize)).type_ != (*param).type_ {
                FIXME!(
                    "Unexpected member parameter type %u, expected %u.\n",
                    (*(*param).members.add(i as usize)).type_,
                    (*param).type_
                );
                return D3DXERR_INVALIDDATA;
            }
            if (*(*param).members.add(i as usize)).param_eval.is_null() {
                TRACE!("Creating preshader for object %u.\n", (*(*param).members.add(i as usize)).object_id);
                object = (*effect).objects.add((*(*param).members.add(i as usize)).object_id as usize);
                ret = d3dx_create_param_eval(
                    core::ptr::addr_of_mut!((*effect).params),
                    (*object).data,
                    (*object).size,
                    (*param).type_,
                    core::ptr::addr_of_mut!((*(*param).members.add(i as usize)).param_eval),
                    get_version_counter_ptr(effect),
                    skip_constants,
                    skip_constants_count,
                );
                if ret < 0 {
                    break;
                }
            }
            i = i.wrapping_add(1);
        }
    }
    ret
}
unsafe extern "C" fn d3dx_parse_resource(
    effect: *mut d3dx_effect,
    data: *const core::ffi::c_char,
    ptr: *mut *const core::ffi::c_char,
    skip_constants: *mut *const core::ffi::c_char,
    skip_constants_count: core::ffi::c_uint,
) -> HRESULT {
    let mut index: core::ffi::c_uint = 0;
    let mut state_index: core::ffi::c_uint = 0;
    let mut usage: core::ffi::c_uint = 0;
    let mut element_index: core::ffi::c_uint = 0;
    let mut technique_index: core::ffi::c_uint = 0;
    let mut param: *mut d3dx_parameter = core::ptr::null_mut();
    let mut object: *mut d3dx_object = core::ptr::null_mut();
    let mut state: *mut d3dx_state = core::ptr::null_mut();
    let mut hr: HRESULT = E_FAIL;

    technique_index = read_u32(ptr);
    TRACE!(b"technique_index: %u.\n\0".as_ptr() as *const core::ffi::c_char, technique_index);

    index = read_u32(ptr);
    TRACE!(b"index: %u.\n\0".as_ptr() as *const core::ffi::c_char, index);

    element_index = read_u32(ptr);
    TRACE!(b"element_index: %u.\n\0".as_ptr() as *const core::ffi::c_char, element_index);

    state_index = read_u32(ptr);
    TRACE!(b"state_index: %u.\n\0".as_ptr() as *const core::ffi::c_char, state_index);

    usage = read_u32(ptr);
    TRACE!(b"usage: %u.\n\0".as_ptr() as *const core::ffi::c_char, usage);

    if technique_index == 0xffffffff {
        let mut parameter: *mut d3dx_parameter = core::ptr::null_mut();
        let mut sampler: *mut d3dx_sampler = core::ptr::null_mut();

        if index >= (*effect).params.count {
            WARN!(
                b"Index out of bounds: index %u >= parameter count %u.\n\0".as_ptr() as *const core::ffi::c_char,
                index,
                (*effect).params.count,
            );
            return E_FAIL;
        }

        parameter = core::ptr::addr_of_mut!((*(*effect).params.parameters.offset(index as isize)).param);
        if element_index != 0xffffffff {
            if element_index >= (*parameter).element_count && (*parameter).element_count != 0 {
                WARN!(
                    b"Index out of bounds: element_index %u >= element_count %u.\n\0".as_ptr() as *const core::ffi::c_char,
                    element_index,
                    (*parameter).element_count,
                );
                return E_FAIL;
            }

            if (*parameter).element_count != 0 {
                parameter = (*parameter).members.offset(element_index as isize) as *mut d3dx_parameter;
            }
        }

        sampler = (*parameter).data as *mut d3dx_sampler;
        if state_index >= (*sampler).state_count {
            WARN!(
                b"Index out of bounds: state_index %u >= state_count %u.\n\0".as_ptr() as *const core::ffi::c_char,
                state_index,
                (*sampler).state_count,
            );
            return E_FAIL;
        }

        state = (*sampler).states.offset(state_index as isize) as *mut d3dx_state;
    } else {
        let mut technique: *mut d3dx_technique = core::ptr::null_mut();
        let mut pass: *mut d3dx_pass = core::ptr::null_mut();

        if technique_index >= (*effect).technique_count {
            WARN!(
                b"Index out of bounds: technique_index %u >= technique_count %u.\n\0".as_ptr() as *const core::ffi::c_char,
                technique_index,
                (*effect).technique_count,
            );
            return E_FAIL;
        }

        technique = (*effect).techniques.offset(technique_index as isize) as *mut d3dx_technique;
        if index >= (*technique).pass_count {
            WARN!(
                b"Index out of bounds: index %u >= pass_count %u.\n\0".as_ptr() as *const core::ffi::c_char,
                index,
                (*technique).pass_count,
            );
            return E_FAIL;
        }

        pass = (*technique).passes.offset(index as isize) as *mut d3dx_pass;
        if state_index >= (*pass).state_count {
            WARN!(
                b"Index out of bounds: state_index %u >= state_count %u.\n\0".as_ptr() as *const core::ffi::c_char,
                state_index,
                (*pass).state_count,
            );
            return E_FAIL;
        }

        state = (*pass).states.offset(state_index as isize) as *mut d3dx_state;
    }

    TRACE!(
        b"State operation %#x (%s).\n\0".as_ptr() as *const core::ffi::c_char,
        (*state).operation,
        state_table[(*state).operation as usize].name,
    );

    param = core::ptr::addr_of_mut!((*state).parameter);
    TRACE!(b"Using object id %u.\n\0".as_ptr() as *const core::ffi::c_char, (*param).object_id);

    object = (*effect).objects.offset((*param).object_id as isize) as *mut d3dx_object;
    TRACE!(
        b"Usage %u: class %s, type %s.\n\0".as_ptr() as *const core::ffi::c_char,
        usage,
        debug_d3dxparameter_class((*param).class),
        debug_d3dxparameter_type((*param).type_),
    );

    if usage == 0 {
        if (*param).type_ as core::ffi::c_uint == D3DXPT_VERTEXSHADER
            || (*param).type_ as core::ffi::c_uint == D3DXPT_PIXELSHADER
        {
            (*state).type_ = ST_CONSTANT;
            hr = d3dx9_copy_data(effect, (*param).object_id, ptr);
            if hr < 0 {
                return hr;
            }

            if !(*object).data.is_null() {
                hr = d3dx9_create_object(effect, object);
                if hr < 0 {
                    return hr;
                }
                hr = d3dx_create_param_eval(
                    core::ptr::addr_of_mut!((*effect).params),
                    (*object).data,
                    (*object).size,
                    (*param).type_,
                    core::ptr::addr_of_mut!((*param).param_eval),
                    get_version_counter_ptr(effect),
                    skip_constants,
                    skip_constants_count,
                );
                if hr < 0 {
                    return hr;
                }
            }
        } else if (*param).type_ as core::ffi::c_uint == D3DXPT_BOOL
            || (*param).type_ as core::ffi::c_uint == D3DXPT_INT
            || (*param).type_ as core::ffi::c_uint == D3DXPT_FLOAT
            || (*param).type_ as core::ffi::c_uint == D3DXPT_STRING
        {
            (*state).type_ = ST_FXLC;
            hr = d3dx9_copy_data(effect, (*param).object_id, ptr);
            if hr < 0 {
                return hr;
            }
            hr = d3dx_create_param_eval(
                core::ptr::addr_of_mut!((*effect).params),
                (*object).data,
                (*object).size,
                (*param).type_,
                core::ptr::addr_of_mut!((*param).param_eval),
                get_version_counter_ptr(effect),
                core::ptr::null_mut(),
                0,
            );
            if hr < 0 {
                return hr;
            }
        } else {
            FIXME!(
                b"Unhandled type %s\n\0".as_ptr() as *const core::ffi::c_char,
                debug_d3dxparameter_type((*param).type_),
            );
        }
    } else if usage == 1 {
        (*state).type_ = ST_PARAMETER;
        hr = d3dx9_copy_data(effect, (*param).object_id, ptr);
        if hr < 0 {
            return hr;
        }

        (*state).referenced_param = get_parameter_by_name(
            core::ptr::addr_of_mut!((*effect).params),
            core::ptr::null_mut(),
            (*object).data as *const core::ffi::c_char,
        );
        if !(*state).referenced_param.is_null() {
            let mut refpar: *mut d3dx_parameter = (*state).referenced_param;

            TRACE!(
                b"Mapping to parameter %p, having object id %u.\n\0".as_ptr() as *const core::ffi::c_char,
                refpar,
                (*refpar).object_id,
            );

            if (*refpar).type_ as core::ffi::c_uint == D3DXPT_VERTEXSHADER
                || (*refpar).type_ as core::ffi::c_uint == D3DXPT_PIXELSHADER
            {
                let mut refobj: *mut d3dx_object = (*effect).objects.offset((*refpar).object_id as isize) as *mut d3dx_object;

                if (*refpar).param_eval.is_null() {
                    hr = d3dx_create_param_eval(
                        core::ptr::addr_of_mut!((*effect).params),
                        (*refobj).data,
                        (*refobj).size,
                        (*refpar).type_,
                        core::ptr::addr_of_mut!((*refpar).param_eval),
                        get_version_counter_ptr(effect),
                        skip_constants,
                        skip_constants_count,
                    );
                    if hr < 0 {
                        return hr;
                    }
                }
            }
        } else {
            FIXME!(
                b"Referenced parameter %s not found.\n\0".as_ptr() as *const core::ffi::c_char,
                (*object).data as *mut core::ffi::c_char,
            );
            return D3DXERR_INVALIDDATA;
        }
    } else if usage == 2 {
        (*state).type_ = ST_ARRAY_SELECTOR;
        hr = d3dx9_copy_data(effect, (*param).object_id, ptr);
        if hr < 0 {
            return hr;
        }
        hr = d3dx_parse_array_selector(effect, state, skip_constants, skip_constants_count);
    } else {
        FIXME!(b"Unknown usage %u.\n\0".as_ptr() as *const core::ffi::c_char, usage);
    }

    return hr;
}
unsafe extern "C" fn param_set_top_level_param(top_level_param: *mut core::ffi::c_void, param: *mut d3dx_parameter) -> BOOL {
    (*param).top_level_param = top_level_param as *mut d3dx_top_level_parameter;
    return (FALSE) as BOOL;
}
unsafe extern "C" fn d3dx_parse_effect(
    effect: *mut d3dx_effect,
    data: *const core::ffi::c_char,
    data_size: UINT,
    start: uint32_t,
    skip_constants: *mut *const core::ffi::c_char,
    skip_constants_count: core::ffi::c_uint,
) -> HRESULT {
    let mut string_count: core::ffi::c_uint = 0;
    let mut resource_count: core::ffi::c_uint = 0;
    let mut params_count: core::ffi::c_uint = 0;
    let mut shader_count: core::ffi::c_uint = 0;
    let mut ptr: *const core::ffi::c_char = data.offset(start as isize);
    let mut i: core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    'err_out: {
        params_count = read_u32(&raw mut ptr);
        TRACE!(b"Parameter count: %u.\n\0".as_ptr() as *const core::ffi::c_char, params_count);

        (*effect).technique_count = read_u32(&raw mut ptr);
        TRACE!(b"Technique count: %u.\n\0".as_ptr() as *const core::ffi::c_char, (*effect).technique_count);

        shader_count = read_u32(&raw mut ptr);
        TRACE!(b"Shader count: %u.\n\0".as_ptr() as *const core::ffi::c_char, shader_count);

        (*effect).object_count = read_u32(&raw mut ptr);
        TRACE!(b"Object count: %u.\n\0".as_ptr() as *const core::ffi::c_char, (*effect).object_count);

        (*effect).objects = calloc(
            (*effect).object_count as size_t,
            core::mem::size_of::<d3dx_object>() as size_t,
        ) as *mut d3dx_object;
        if (*effect).objects.is_null() {
            ERR!(b"Out of memory.\n\0".as_ptr() as *const core::ffi::c_char);
            hr = E_OUTOFMEMORY;
            break 'err_out;
        }

        hr = d3dx_init_parameters_store(&raw mut (*effect).params, params_count);
        if hr < 0 {
            hr = E_OUTOFMEMORY;
            break 'err_out;
        }

        i = 0;
        while i < (*effect).params.count {
            param_set_magic_number(&raw mut (*(*effect).params.parameters.offset(i as isize)).param);
            hr = d3dx_parse_effect_parameter(
                effect,
                (*effect).params.parameters.offset(i as isize) as *mut d3dx_top_level_parameter,
                data,
                &raw mut ptr,
            );
            if hr != D3D_OK {
                WARN!(b"Failed to parse parameter %u.\n\0".as_ptr() as *const core::ffi::c_char, i);
                break 'err_out;
            }
            walk_parameter_tree(
                &raw mut (*(*effect).params.parameters.offset(i as isize)).param,
                Some(param_set_top_level_param),
                (*effect).params.parameters.offset(i as isize) as *mut core::ffi::c_void,
            );
            add_param_to_tree(
                effect,
                &raw mut (*(*effect).params.parameters.offset(i as isize)).param,
                core::ptr::null_mut(),
                0,
                0,
            );
            i = i.wrapping_add(1);
        }

        if (*effect).technique_count != 0 {
            (*effect).techniques = calloc(
                (*effect).technique_count as size_t,
                core::mem::size_of::<d3dx_technique>() as size_t,
            ) as *mut d3dx_technique;
            if (*effect).techniques.is_null() {
                ERR!(b"Out of memory.\n\0".as_ptr() as *const core::ffi::c_char);
                hr = E_OUTOFMEMORY;
                break 'err_out;
            }

            i = 0;
            while i < (*effect).technique_count {
                TRACE!(b"Parsing technique %u.\n\0".as_ptr() as *const core::ffi::c_char, i);
                hr = d3dx_parse_effect_technique(
                    effect,
                    (*effect).techniques.offset(i as isize) as *mut d3dx_technique,
                    data,
                    &raw mut ptr,
                );
                if hr != D3D_OK {
                    WARN!(b"Failed to parse technique %u.\n\0".as_ptr() as *const core::ffi::c_char, i);
                    break 'err_out;
                }
                i = i.wrapping_add(1);
            }
        }

        string_count = read_u32(&raw mut ptr);
        TRACE!(b"String count: %u.\n\0".as_ptr() as *const core::ffi::c_char, string_count);

        resource_count = read_u32(&raw mut ptr);
        TRACE!(b"Resource count: %u.\n\0".as_ptr() as *const core::ffi::c_char, resource_count);

        i = 0;
        while i < string_count {
            let mut id: core::ffi::c_uint = 0;
            id = read_u32(&raw mut ptr);
            TRACE!(b"id: %u.\n\0".as_ptr() as *const core::ffi::c_char, id);

            hr = d3dx9_copy_data(effect, id, &raw mut ptr);
            if hr < 0 {
                break 'err_out;
            }

            if !(*(*effect).objects.offset(id as isize)).data.is_null() {
                hr = d3dx9_create_object(
                    effect,
                    (*effect).objects.offset(id as isize) as *mut d3dx_object,
                );
                if hr < 0 {
                    break 'err_out;
                }
            }
            i = i.wrapping_add(1);
        }

        i = 0;
        while i < resource_count {
            TRACE!(b"parse resource %u.\n\0".as_ptr() as *const core::ffi::c_char, i);
            hr = d3dx_parse_resource(effect, data, &raw mut ptr, skip_constants, skip_constants_count);
            if hr != D3D_OK {
                WARN!(b"Failed to parse resource %u.\n\0".as_ptr() as *const core::ffi::c_char, i);
                break 'err_out;
            }
            i = i.wrapping_add(1);
        }

        i = 0;
        while i < (*effect).params.count {
            hr = d3dx_pool_sync_shared_parameter(
                (*effect).pool as *mut d3dx_effect_pool,
                (*effect).params.parameters.offset(i as isize) as *mut d3dx_top_level_parameter,
            );
            if hr < 0 {
                break 'err_out;
            }
            (*(*effect).params.parameters.offset(i as isize)).version_counter =
                get_version_counter_ptr(effect);
            set_dirty(&raw mut (*(*effect).params.parameters.offset(i as isize)).param);
            i = i.wrapping_add(1);
        }
        return D3D_OK;
    }

    if !(*effect).techniques.is_null() {
        i = 0;
        while i < (*effect).technique_count {
            free_technique((*effect).techniques.offset(i as isize) as *mut d3dx_technique);
            i = i.wrapping_add(1);
        }
        free((*effect).techniques as *mut core::ffi::c_void);
        (*effect).techniques = core::ptr::null_mut::<d3dx_technique>();
    }

    d3dx_parameters_store_cleanup(&raw mut (*effect).params);

    if !(*effect).objects.is_null() {
        i = 0;
        while i < (*effect).object_count {
            free_object((*effect).objects.offset(i as isize) as *mut d3dx_object);
            i = i.wrapping_add(1);
        }
        free((*effect).objects as *mut core::ffi::c_void);
        (*effect).objects = core::ptr::null_mut::<d3dx_object>();
    }

    hr
}
unsafe extern "C" fn next_valid_constant_name(string: *mut *mut core::ffi::c_char) -> *mut core::ffi::c_char {
    let mut ret: *mut core::ffi::c_char = *string;
    let mut next: *mut core::ffi::c_char;
    while *ret != 0 && isalpha(*ret as i32) == 0 && *ret != '_' as core::ffi::c_char {
        ret = ret.offset(1);
    }
    if *ret == 0 {
        return core::ptr::null_mut();
    }
    next = ret.offset(1 as isize);
    while isalpha(*next as i32) != 0
        || isdigit(*next as i32) != 0
        || *next == '_' as core::ffi::c_char
    {
        next = next.offset(1);
    }
    if *next != 0 {
        let fresh29 = next;
        next = next.offset(1);
        *fresh29 = 0 as core::ffi::c_char;
    }
    *string = next;
    return ret;
}
unsafe extern "C" fn parse_skip_constants_string(skip_constants_string: *mut core::ffi::c_char, names_count: *mut core::ffi::c_uint) -> *mut *const core::ffi::c_char {
    let mut names: *mut *const core::ffi::c_char = core::ptr::null_mut();
    let mut new_alloc: *mut *const core::ffi::c_char = core::ptr::null_mut();
    let mut name: *const core::ffi::c_char = core::ptr::null();
    let mut s: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut size: core::ffi::c_uint = INITIAL_CONST_NAMES_SIZE as core::ffi::c_uint;

    names = malloc(
        (core::mem::size_of::<*const core::ffi::c_char>() as usize).wrapping_mul(size as usize),
    ) as *mut *const core::ffi::c_char;
    if names.is_null() {
        return core::ptr::null_mut();
    }

    *names_count = 0 as core::ffi::c_uint;
    s = skip_constants_string;
    loop {
        name = next_valid_constant_name(core::ptr::addr_of_mut!(s));
        if name.is_null() {
            break;
        }
        if *names_count == size {
            size = size.wrapping_mul(2 as core::ffi::c_uint);
            new_alloc = realloc(
                names as *mut core::ffi::c_void,
                (core::mem::size_of::<*const core::ffi::c_char>() as usize).wrapping_mul(size as usize),
            ) as *mut *const core::ffi::c_char;
            if new_alloc.is_null() {
                free(names as *mut core::ffi::c_void);
                return core::ptr::null_mut();
            }
            names = new_alloc;
        }
        let idx: core::ffi::c_uint = *names_count;
        *names_count = idx.wrapping_add(1);
        *names.add(idx as usize) = name;
    }
    new_alloc = realloc(
        names as *mut core::ffi::c_void,
        (*names_count as usize).wrapping_mul(core::mem::size_of::<*const core::ffi::c_char>() as usize),
    ) as *mut *const core::ffi::c_char;
    if new_alloc.is_null() {
        return names;
    }
    new_alloc
}
unsafe extern "C" fn d3dx9_effect_init_from_binary(
    effect: *mut d3dx_effect,
    device: *mut IDirect3DDevice9,
    data: *const core::ffi::c_char,
    data_size: SIZE_T,
    flags: core::ffi::c_uint,
    pool: *mut ID3DXEffectPool,
    skip_constants_string: *const core::ffi::c_char,
) -> HRESULT {
    let mut skip_constants_count: core::ffi::c_uint = 0;
    let mut skip_constants_buffer: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut skip_constants: *mut *const core::ffi::c_char = core::ptr::null_mut();
    let mut ptr: *const core::ffi::c_char = data;
    let mut tag: uint32_t = 0;
    let mut offset: uint32_t = 0;
    let mut i: core::ffi::c_uint = 0;
    let mut j: core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    (*effect).ID3DXEffect_iface.lpVtbl = if d3dx_sdk_version() >= 26 {
        &raw const ID3DXEffect_Vtbl as *const ID3DXEffectVtbl
    } else {
        &raw const ID3DXEffect_Vtbl_v24 as *const ID3DXEffectVtbl
    };
    (*effect).ref_ = 1;

    (*effect).flags = flags as DWORD;

    list_init(core::ptr::addr_of_mut!((*effect).parameter_block_list));

    tag = read_u32(&mut ptr);

    if (flags & D3DXFX_NOT_CLONEABLE) == 0 {
        (*effect).source = malloc(data_size as size_t) as *mut core::ffi::c_char;
        if (*effect).source.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            (*effect).source as *mut core::ffi::c_void,
            data as *const core::ffi::c_void,
            data_size as size_t,
        );
        (*effect).source_size = data_size;
    }

    if !pool.is_null() {
        (*effect).pool = unsafe_impl_from_ID3DXEffectPool(pool);
        (*(*pool).lpVtbl).AddRef.unwrap_unchecked()(pool);
    }

    IDirect3DDevice9_AddRef(device);
    (*effect).device = device;

    'fail: {
        if !skip_constants_string.is_null() {
            if (flags & D3DXFX_NOT_CLONEABLE) == 0 {
                (*effect).skip_constants_string = strdup(skip_constants_string);
                if (*effect).skip_constants_string.is_null() {
                    hr = E_OUTOFMEMORY;
                    break 'fail;
                }
            }

            skip_constants_buffer = strdup(skip_constants_string);
            if skip_constants_buffer.is_null() {
                hr = E_OUTOFMEMORY;
                break 'fail;
            }

            skip_constants = parse_skip_constants_string(skip_constants_buffer, &mut skip_constants_count);
            if skip_constants.is_null() {
                free((skip_constants_buffer).cast());
                hr = E_OUTOFMEMORY;
                break 'fail;
            }
        }

        offset = read_u32(&mut ptr);

        hr = d3dx_parse_effect(
            effect,
            ptr,
            data_size as UINT,
            offset,
            skip_constants,
            skip_constants_count,
        );
        if hr != D3D_OK {
            free((skip_constants_buffer).cast());
            free((skip_constants).cast());
            break 'fail;
        }

        i = 0;
        while i < skip_constants_count {
            let mut param: *mut d3dx_parameter = core::ptr::null_mut();
            param = get_parameter_by_name(
                core::ptr::addr_of_mut!((*effect).params),
                core::ptr::null_mut(),
                *skip_constants.offset(i as isize),
            );
            if !param.is_null() {
                j = 0;
                while j < (*effect).technique_count {
                    if is_parameter_used(param, (*effect).techniques.offset(j as isize)) != 0 {
                        WARN!(
                            b"skip_constants parameter %s is used in technique %u.\n\0".as_ptr()
                                as *const core::ffi::c_char,
                            debugstr_a(*skip_constants.offset(i as isize)),
                            j,
                        );
                        free((skip_constants_buffer).cast());
                        free((skip_constants).cast());
                        hr = D3DERR_INVALIDCALL;
                        break 'fail;
                    }
                    j = j.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }

        free((skip_constants_buffer).cast());
        free((skip_constants).cast());

        /* initialize defaults - check because of unsupported ascii effects */
        if !(*effect).techniques.is_null() {
            (*effect).active_technique = (*effect).techniques.offset(0 as isize);
            (*effect).active_pass = core::ptr::null_mut();
        }

        return D3D_OK;
    }

    if !(*effect).techniques.is_null() {
        i = 0;
        while i < (*effect).technique_count {
            free_technique((*effect).techniques.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*effect).techniques as *mut core::ffi::c_void);
    }

    if !(*effect).params.parameters.is_null() {
        i = 0;
        while i < (*effect).params.count {
            free_top_level_parameter((*effect).params.parameters.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*effect).params.parameters as *mut core::ffi::c_void);
    }

    if !(*effect).objects.is_null() {
        i = 0;
        while i < (*effect).object_count {
            free_object((*effect).objects.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*effect).objects as *mut core::ffi::c_void);
    }

    IDirect3DDevice9_Release((*effect).device);
    if !pool.is_null() {
        (*(*pool).lpVtbl).Release.unwrap_unchecked()(pool);
    }
    free((*effect).source as *mut core::ffi::c_void);
    free((*effect).skip_constants_string as *mut core::ffi::c_void);
    return hr;
}
unsafe extern "C" fn d3dx9_effect_init(
    effect: *mut d3dx_effect,
    device: *mut IDirect3DDevice9,
    data: *const core::ffi::c_char,
    data_size: SIZE_T,
    defines: *const D3D_SHADER_MACRO,
    include: *mut ID3DInclude,
    flags: UINT,
    errors: *mut *mut ID3DBlob,
    pool: *mut ID3DXEffectPool,
    skip_constants_string: *const core::ffi::c_char,
) -> HRESULT {
    // C: `#if D3DX_SDK_VERSION <= 36` BACKWARDS_COMPATIBILITY `#else` 0 -- the cell's version.
    let mut compile_flags: UINT = if d3dx_sdk_version() <= 36 {
        D3DCOMPILE_ENABLE_BACKWARDS_COMPATIBILITY
    } else {
        0
    };
    let mut bytecode: *mut ID3DBlob = core::ptr::null_mut();
    let mut temp_errors: *mut ID3DBlob = core::ptr::null_mut();
    let mut ptr: *const core::ffi::c_char = data;
    let mut tag: core::ffi::c_uint;
    let mut hr: HRESULT;

    tag = read_u32(&raw mut ptr) as core::ffi::c_uint;

    if tag == d3dx9_effect_version(9, 1) {
        return d3dx9_effect_init_from_binary(
            effect,
            device,
            data,
            data_size,
            flags,
            pool,
            skip_constants_string,
        );
    }

    compile_flags |= flags & !((D3DXFX_NOT_CLONEABLE | D3DXFX_LARGEADDRESSAWARE) as UINT);
    hr = D3DCompile(
        data as *const core::ffi::c_void,
        data_size,
        core::ptr::null(),
        defines,
        include,
        core::ptr::null(),
        b"fx_2_0\0".as_ptr() as *const core::ffi::c_char,
        compile_flags,
        0,
        &raw mut bytecode,
        &raw mut temp_errors,
    );
    if hr < 0 {
        WARN!(b"Failed to compile ASCII effect.\n\0".as_ptr() as *const core::ffi::c_char);
        if !bytecode.is_null() {
            ID3D10Blob_Release(bytecode as *mut ID3D10Blob);
        }
        if !temp_errors.is_null() {
            let mut error_string: *const core::ffi::c_char =
                ID3D10Blob_GetBufferPointer(temp_errors as *mut ID3D10Blob) as *const core::ffi::c_char;
            let mut string_ptr: *const core::ffi::c_char = core::ptr::null();

            while *error_string != 0 {
                string_ptr = error_string;
                while *string_ptr != 0
                    && *string_ptr != b'\n' as core::ffi::c_char
                    && *string_ptr != b'\r' as core::ffi::c_char
                    && (string_ptr.offset_from(error_string) as core::ffi::c_longlong)
                        < 80
                {
                    string_ptr = string_ptr.offset(1);
                }
                error_string = string_ptr;
                while *error_string == b'\n' as core::ffi::c_char
                    || *error_string == b'\r' as core::ffi::c_char
                {
                    error_string = error_string.offset(1);
                }
            }
        }
        if !errors.is_null() {
            *errors = temp_errors;
        } else if !temp_errors.is_null() {
            ID3D10Blob_Release(temp_errors as *mut ID3D10Blob);
        }
        return hr;
    }
    if bytecode.is_null() {
        WARN!(b"No output from effect compilation.\n\0".as_ptr() as *const core::ffi::c_char);
        return D3DERR_INVALIDCALL;
    }
    if !errors.is_null() {
        *errors = temp_errors;
    } else if !temp_errors.is_null() {
        ID3D10Blob_Release(temp_errors as *mut ID3D10Blob);
    }

    hr = d3dx9_effect_init_from_binary(
        effect,
        device,
        ID3D10Blob_GetBufferPointer(bytecode as *mut ID3D10Blob) as *const core::ffi::c_char,
        ID3D10Blob_GetBufferSize(bytecode as *mut ID3D10Blob),
        flags,
        pool,
        skip_constants_string,
    );
    ID3D10Blob_Release(bytecode as *mut ID3D10Blob);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectEx(
    device: *mut IDirect3DDevice9,
    srcdata: *const core::ffi::c_void,
    srcdatalen: UINT,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    skip_constants: *const core::ffi::c_char,
    flags: DWORD,
    pool: *mut ID3DXEffectPool,
    effect: *mut *mut ID3DXEffect,
    compilation_errors: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut object: *mut d3dx_effect = core::ptr::null_mut();
    let mut hr: HRESULT;

    if !effect.is_null() {
        *effect = core::ptr::null_mut();
    }
    if !compilation_errors.is_null() {
        *compilation_errors = core::ptr::null_mut();
    }

    if device.is_null() || srcdata.is_null() {
        return D3DERR_INVALIDCALL;
    }

    if srcdatalen == 0 {
        return E_FAIL;
    }

    if effect.is_null() {
        return D3D_OK;
    }

    object = calloc(1, core::mem::size_of::<d3dx_effect>())
        as *mut d3dx_effect;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3dx9_effect_init(
        object,
        device,
        srcdata as *const core::ffi::c_char,
        srcdatalen as SIZE_T,
        defines as *const D3D_SHADER_MACRO,
        include as *mut ID3DInclude,
        flags as UINT,
        compilation_errors as *mut *mut ID3DBlob,
        pool,
        skip_constants,
    );
    if hr < 0 {
        WARN!("Failed to create effect object, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *effect = core::ptr::addr_of_mut!((*object).ID3DXEffect_iface) as *mut ID3DXEffect;

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffect(
    device: *mut IDirect3DDevice9,
    data: *const core::ffi::c_void,
    data_size: UINT,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    flags: DWORD,
    pool: *mut ID3DXEffectPool,
    effect: *mut *mut ID3DXEffect,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    TRACE!("device %p, data %p, data_size %u, defines %p, include %p, flags %#lx, pool %p, effect %p, messages %p.\n", device, data, data_size, defines, include, flags, pool, effect, messages);
    D3DXCreateEffectEx(device, data, data_size, defines, include, core::ptr::null(), flags, pool, effect, messages)
}
unsafe extern "C" fn d3dx9_effect_compiler_init(
    compiler: *mut ID3DXEffectCompilerImpl,
    data: *const ::core::ffi::c_char,
    data_size: SIZE_T,
    defines: *const D3D_SHADER_MACRO,
    include: *mut ID3DInclude,
    eflags: UINT,
    messages: *mut *mut ID3DBlob,
) -> HRESULT {
    TRACE!("compiler %p, data %p, data_size %Iu, defines %p, include %p, eflags %#x, messages %p.\n",
            compiler, data, data_size, defines, include, eflags, messages);
    (*compiler).ID3DXEffectCompiler_iface.lpVtbl =
        &raw const ID3DXEffectCompiler_Vtbl as *const ID3DXEffectCompilerVtbl;
    (*compiler).ref_ = 1 as LONG;

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectCompiler(
    data: *const ::core::ffi::c_char,
    data_size: UINT,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    flags: DWORD,
    compiler: *mut *mut ID3DXEffectCompiler,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut object: *mut ID3DXEffectCompilerImpl = core::ptr::null_mut();
    let mut hr: HRESULT;

    if data.is_null() || compiler.is_null() {
        WARN!("Invalid arguments supplied\n");
        return D3DERR_INVALIDCALL;
    }

    object = calloc(
        1,
        (core::mem::size_of::<ID3DXEffectCompilerImpl>() as SIZE_T) as _,
    ) as *mut ID3DXEffectCompilerImpl;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3dx9_effect_compiler_init(
        object,
        data,
        data_size as SIZE_T,
        defines as *const D3D_SHADER_MACRO,
        include as *mut ID3DInclude,
        flags as UINT,
        messages as *mut *mut ID3DBlob,
    );
    if hr < 0 {
        WARN!("Failed to initialize effect compiler\n");
        free(object as *mut ::core::ffi::c_void);
        return hr;
    }

    *compiler = core::ptr::addr_of_mut!((*object).ID3DXEffectCompiler_iface) as *mut ID3DXEffectCompiler;

    return D3D_OK;
}

unsafe extern "system" fn d3dx_effect_pool_QueryInterface(iface: *mut ID3DXEffectPool, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &IID_IUnknown) || IsEqualGUID!(riid, &IID_ID3DXEffectPool) {
        ((*(*iface).lpVtbl).AddRef.unwrap_unchecked())(iface);
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"Interface %s not found\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    return E_NOINTERFACE;
}

unsafe extern "system" fn d3dx_effect_pool_AddRef(iface: *mut ID3DXEffectPool) -> ULONG {
    let pool: *mut d3dx_effect_pool = impl_from_ID3DXEffectPool(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*pool).refcount) as *mut core::ffi::c_long) as ULONG;
    TRACE!("%p increasing refcount to %lu.\n", pool, refcount);

    refcount
}
unsafe extern "C" fn free_effect_pool(pool: *mut d3dx_effect_pool) {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < (*pool).size {
        if (*(*pool).shared_data.add(i as usize)).count != 0 {
            let mut j: ::core::ffi::c_uint;
            WARN!(b"Releasing pool with referenced parameters.\n\0".as_ptr() as *const ::core::ffi::c_char);
            param_set_data_pointer(
                core::ptr::addr_of_mut!(
                    (**(*(*pool).shared_data.add(i as usize)).parameters.add(0 as usize)).param
                ),
                core::ptr::null_mut(),
                (FALSE) as BOOL,
                (TRUE) as BOOL,
            );
            (**(*(*pool).shared_data.add(i as usize)).parameters.add(0 as usize)).shared_data =
                core::ptr::null_mut();

            j = 1 as ::core::ffi::c_uint;
            while j < (*(*pool).shared_data.add(i as usize)).count {
                walk_parameter_tree(
                    core::ptr::addr_of_mut!(
                        (**(*(*pool).shared_data.add(i as usize)).parameters.add(j as usize)).param
                    ),
                    Some(
                        param_zero_data_func
                            as unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut d3dx_parameter) -> BOOL,
                    ),
                    core::ptr::null_mut(),
                );
                (**(*(*pool).shared_data.add(i as usize)).parameters.add(j as usize)).shared_data =
                    core::ptr::null_mut();
                j = j.wrapping_add(1);
            }
            free((*(*pool).shared_data.add(i as usize)).parameters as *mut ::core::ffi::c_void);
        }
        i = i.wrapping_add(1);
    }
    free((*pool).shared_data as *mut ::core::ffi::c_void);
    free(pool as *mut ::core::ffi::c_void);
}

unsafe extern "system" fn d3dx_effect_pool_Release(iface: *mut ID3DXEffectPool) -> ULONG {
    let pool: *mut d3dx_effect_pool = impl_from_ID3DXEffectPool(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*pool).refcount) as *mut ::core::ffi::c_long) as ULONG;
    TRACE!("%p decreasing refcount to %lu.\n", pool, refcount);

    if refcount == 0 {
        free_effect_pool(pool);
    }

    refcount
}
unsafe extern "C" fn unsafe_impl_from_ID3DXEffectPool(iface: *mut ID3DXEffectPool) -> *mut d3dx_effect_pool {
    if iface.is_null() {
        return core::ptr::null_mut();
    }

    assert!((*iface).lpVtbl == core::ptr::addr_of!(ID3DXEffectPool_Vtbl));
    impl_from_ID3DXEffectPool(iface)
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectPool(pool: *mut *mut ID3DXEffectPool) -> HRESULT {
    TRACE!("pool %p.\n", pool);
    let mut object: *mut d3dx_effect_pool = core::ptr::null_mut();

    if pool.is_null() {
        return D3DERR_INVALIDCALL;
    }

    object = calloc(1 as size_t, core::mem::size_of::<d3dx_effect_pool>() as size_t) as *mut d3dx_effect_pool;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3DXEffectPool_iface.lpVtbl = &raw const ID3DXEffectPool_Vtbl as *const ID3DXEffectPoolVtbl;
    (*object).refcount = 1;

    *pool = &raw mut (*object).ID3DXEffectPool_iface;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectFromFileExW(
    device: *mut IDirect3DDevice9,
    srcfile: *const WCHAR,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    skipconstants: *const core::ffi::c_char,
    flags: DWORD,
    pool: *mut ID3DXEffectPool,
    effect: *mut *mut ID3DXEffect,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    TRACE!("device %p, srcfile %s, defines %p, include %p, skipconstants %s, flags %#lx, pool %p, effect %p, messages %p.\n",
            device, debugstr_w(srcfile), defines, include, debugstr_a(skipconstants),
            flags, pool, effect, messages);
    let mut include_from_file: d3dx_include_from_file = core::mem::zeroed();
    let mut buffer: *const core::ffi::c_void = core::ptr::null();
    let mut size: core::ffi::c_uint = 0;
    let mut filename_a: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut ret: HRESULT;
    let mut include = include;

    if device.is_null() || srcfile.is_null() {
        return D3DERR_INVALIDCALL;
    }

    if include.is_null() {
        include_from_file.ID3DXInclude_iface.lpVtbl =
            core::ptr::addr_of!(d3dx_include_from_file_vtbl) as *const ID3DXIncludeVtbl;
        include = core::ptr::addr_of_mut!(include_from_file.ID3DXInclude_iface) as *mut ID3DXInclude;
    }

    size = WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        srcfile as LPCWSTR,
        -(1 as core::ffi::c_int),
        core::ptr::null_mut::<CHAR>(),
        0 as core::ffi::c_int,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    ) as core::ffi::c_uint;
    filename_a = malloc(size as usize) as *mut core::ffi::c_char;
    if filename_a.is_null() {
        return E_OUTOFMEMORY;
    }
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        srcfile as LPCWSTR,
        -(1 as core::ffi::c_int),
        filename_a as LPSTR,
        size as core::ffi::c_int,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    );

    EnterCriticalSection(core::ptr::addr_of_mut!(from_file_mutex));
    ret = ID3DXInclude_Open(
        include,
        D3DXINC_LOCAL,
        filename_a,
        core::ptr::null::<core::ffi::c_void>(),
        &mut buffer,
        &mut size,
    );
    if ret < 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!(from_file_mutex));
        free(filename_a as *mut core::ffi::c_void);
        return D3DXERR_INVALIDDATA;
    }

    ret = D3DXCreateEffectEx(
        device,
        buffer,
        size as UINT,
        defines,
        include,
        skipconstants,
        flags,
        pool,
        effect,
        messages,
    );

    ID3DXInclude_Close(include, buffer);
    LeaveCriticalSection(core::ptr::addr_of_mut!(from_file_mutex));
    free(filename_a as *mut core::ffi::c_void);
    ret
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectFromFileExA(
    device: *mut IDirect3DDevice9,
    srcfile: *const core::ffi::c_char,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    skipconstants: *const core::ffi::c_char,
    flags: DWORD,
    pool: *mut ID3DXEffectPool,
    effect: *mut *mut ID3DXEffect,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    TRACE!("device %p, srcfile %s, defines %p, include %p, skipconstants %s, flags %#lx, pool %p, effect %p, messages %p.\n",
            device, debugstr_a(srcfile), defines, include, debugstr_a(skipconstants),
            flags, pool, effect, messages);
    let mut srcfileW: *mut WCHAR = core::ptr::null_mut();
    let mut ret: HRESULT = 0;
    let mut len: DWORD = 0;

    if srcfile.is_null() {
        return D3DERR_INVALIDCALL;
    }

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        srcfile as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::null_mut::<WCHAR>(),
        0 as core::ffi::c_int,
    ) as DWORD;
    srcfileW = malloc(
        (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if srcfileW.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        srcfile as LPCSTR,
        -(1 as core::ffi::c_int),
        srcfileW as LPWSTR,
        len as core::ffi::c_int,
    );

    ret = D3DXCreateEffectFromFileExW(
        device,
        srcfileW,
        defines,
        include,
        skipconstants,
        flags,
        pool,
        effect,
        messages,
    );
    free(srcfileW as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectFromFileW(
    device: *mut IDirect3DDevice9,
    srcfile: *const WCHAR,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    flags: DWORD,
    pool: *mut ID3DXEffectPool,
    effect: *mut *mut ID3DXEffect,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    TRACE!("(void): relay\n");
    D3DXCreateEffectFromFileExW(device, srcfile, defines, include, core::ptr::null(), flags, pool, effect, messages)
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectFromFileA(
    device: *mut IDirect3DDevice9,
    srcfile: *const i8,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    flags: DWORD,
    pool: *mut ID3DXEffectPool,
    effect: *mut *mut ID3DXEffect,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    TRACE!("(void): relay\n");
    D3DXCreateEffectFromFileExA(device, srcfile, defines, include, core::ptr::null(), flags, pool, effect, messages)
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectFromResourceExW(
    device: *mut IDirect3DDevice9,
    srcmodule: HMODULE,
    srcresource: *const WCHAR,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    skipconstants: *const core::ffi::c_char,
    flags: DWORD,
    pool: *mut ID3DXEffectPool,
    effect: *mut *mut ID3DXEffect,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    TRACE!("device %p, srcmodule %p, srcresource %s, defines %p, include %p, skipconstants %s, flags %#lx, pool %p, effect %p, messages %p.\n",
            device, srcmodule, debugstr_w(srcresource), defines, include, debugstr_a(skipconstants),
            flags, pool, effect, messages);
    let mut resinfo: HRSRC = core::ptr::null_mut();
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;

    if device.is_null() {
        return D3DERR_INVALIDCALL;
    }
    resinfo = FindResourceW(srcmodule, srcresource as LPCWSTR, RT_RCDATA as LPCWSTR);
    if resinfo.is_null() {
        return D3DXERR_INVALIDDATA;
    }
    if load_resource_into_memory(srcmodule, resinfo, core::ptr::addr_of_mut!(buffer), core::ptr::addr_of_mut!(size)) < 0 {
        return D3DXERR_INVALIDDATA;
    }
    D3DXCreateEffectEx(
        device,
        buffer,
        size as UINT,
        defines,
        include,
        skipconstants,
        flags,
        pool,
        effect,
        messages,
    )
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectFromResourceExA(
    device: *mut IDirect3DDevice9,
    srcmodule: HMODULE,
    srcresource: *const core::ffi::c_char,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    skipconstants: *const core::ffi::c_char,
    flags: DWORD,
    pool: *mut ID3DXEffectPool,
    effect: *mut *mut ID3DXEffect,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    TRACE!("device %p, srcmodule %p, srcresource %s, defines %p, include %p, skipconstants %s, flags %#lx, pool %p, effect %p, messages %p.\n",
            device, srcmodule, debugstr_a(srcresource), defines, include, debugstr_a(skipconstants),
            flags, pool, effect, messages);
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;

    if device.is_null() {
        return D3DERR_INVALIDCALL;
    }

    let resinfo: HRSRC = FindResourceA(
        srcmodule,
        srcresource as LPCSTR,
        RT_RCDATA as *const core::ffi::c_char as LPCSTR,
    );
    if resinfo.is_null() {
        return D3DXERR_INVALIDDATA;
    }

    if load_resource_into_memory(srcmodule, resinfo, &raw mut buffer, &raw mut size)
        < 0
    {
        return D3DXERR_INVALIDDATA;
    }

    D3DXCreateEffectEx(
        device,
        buffer,
        size as UINT,
        defines,
        include,
        skipconstants,
        flags,
        pool,
        effect,
        messages,
    )
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectFromResourceW(
    device: *mut IDirect3DDevice9,
    srcmodule: HMODULE,
    srcresource: *const WCHAR,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    flags: DWORD,
    pool: *mut ID3DXEffectPool,
    effect: *mut *mut ID3DXEffect,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    TRACE!("(void): relay\n");
    D3DXCreateEffectFromResourceExW(device, srcmodule, srcresource, defines, include, core::ptr::null(), flags, pool, effect, messages)
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectFromResourceA(
    device: *mut IDirect3DDevice9,
    srcmodule: HMODULE,
    srcresource: *const i8,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    flags: DWORD,
    pool: *mut ID3DXEffectPool,
    effect: *mut *mut ID3DXEffect,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    TRACE!("(void): relay\n");
    D3DXCreateEffectFromResourceExA(device, srcmodule, srcresource, defines, include, core::ptr::null(), flags, pool, effect, messages)
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectCompilerFromFileW(
    srcfile: *const WCHAR,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    flags: DWORD,
    compiler: *mut *mut ID3DXEffectCompiler,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    TRACE!("srcfile %s, defines %p, include %p, flags %#lx, compiler %p, messages %p.\n",
            debugstr_w(srcfile), defines, include, flags, compiler, messages);
    let mut buffer: *mut ::core::ffi::c_void = core::ptr::null_mut();
    let mut ret: HRESULT;
    let mut size: DWORD = core::mem::zeroed();

    if srcfile.is_null() {
        return D3DERR_INVALIDCALL;
    }

    ret = map_view_of_file(srcfile, core::ptr::addr_of_mut!(buffer), core::ptr::addr_of_mut!(size));

    if ret < 0 {
        return D3DXERR_INVALIDDATA;
    }

    ret = D3DXCreateEffectCompiler(
        buffer as *const ::core::ffi::c_char,
        size as UINT,
        defines,
        include,
        flags,
        compiler,
        messages,
    );
    UnmapViewOfFile(buffer as LPCVOID);

    ret
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectCompilerFromFileA(
    srcfile: *const c_char,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    flags: DWORD,
    compiler: *mut *mut ID3DXEffectCompiler,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut srcfileW: *mut WCHAR = core::ptr::null_mut();
    let mut ret: HRESULT = 0;
    let mut len: DWORD = 0;

    WINE_TRACE!("srcfile %s, defines %p, include %p, flags %#lx, compiler %p, messages %p.\n", debugstr_a(srcfile), defines, include, flags, compiler, messages);

    if srcfile.is_null() {
        return D3DERR_INVALIDCALL;
    }

    len = MultiByteToWideChar(
        CP_ACP,
        0,
        srcfile,
        -1,
        core::ptr::null_mut(),
        0,
    ) as DWORD;

    srcfileW = malloc(
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if srcfileW.is_null() {
        return E_OUTOFMEMORY;
    }

    MultiByteToWideChar(
        CP_ACP,
        0,
        srcfile,
        -1,
        srcfileW,
        len as c_int,
    );

    ret = D3DXCreateEffectCompilerFromFileW(srcfileW, defines, include, flags, compiler, messages);
    free(srcfileW as *mut c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectCompilerFromResourceA(
    srcmodule: HMODULE,
    srcresource: *const ::core::ffi::c_char,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    flags: DWORD,
    compiler: *mut *mut ID3DXEffectCompiler,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    TRACE!("srcmodule %p, srcresource %s, defines %p, include %p, flags %#lx, compiler %p, messages %p.\n",
            srcmodule, debugstr_a(srcresource), defines, include, flags, compiler, messages);
    let mut resinfo: HRSRC;
    let mut buffer: *mut ::core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;

    resinfo = FindResourceA(srcmodule, srcresource, RT_RCDATA as LPCSTR);
    if resinfo.is_null() {
        return D3DXERR_INVALIDDATA;
    }

    if load_resource_into_memory(srcmodule, resinfo, &mut buffer, &mut size) < 0 {
        return D3DXERR_INVALIDDATA;
    }

    return D3DXCreateEffectCompiler(
        buffer as *const ::core::ffi::c_char,
        size as UINT,
        defines,
        include,
        flags,
        compiler,
        messages,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateEffectCompilerFromResourceW(
    srcmodule: HMODULE,
    srcresource: *const WCHAR,
    defines: *const D3DXMACRO,
    include: *mut ID3DXInclude,
    flags: DWORD,
    compiler: *mut *mut ID3DXEffectCompiler,
    messages: *mut *mut ID3DXBuffer,
) -> HRESULT {
    TRACE!("srcmodule %p, srcresource %s, defines %p, include %p, flags %#lx, compiler %p, messages %p.\n",
            srcmodule, debugstr_w(srcresource), defines, include, flags, compiler, messages);
    let mut resinfo: HRSRC = core::ptr::null_mut();
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;

    resinfo = FindResourceW(srcmodule, srcresource, RT_RCDATA as LPCWSTR);
    if resinfo.is_null() {
        return D3DXERR_INVALIDDATA as HRESULT;
    }

    if load_resource_into_memory(srcmodule, resinfo, &raw mut buffer, &raw mut size) < 0 {
        return D3DXERR_INVALIDDATA as HRESULT;
    }

    return D3DXCreateEffectCompiler(
        buffer as *const core::ffi::c_char,
        size as UINT,
        defines,
        include,
        flags,
        compiler,
        messages,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXDisassembleEffect(
    effect: *mut ID3DXEffect,
    enable_color_code: BOOL,
    disassembly: *mut *mut ID3DXBuffer,
) -> HRESULT {
    FIXME!("(%p, %u, %p): stub\n", effect, enable_color_code, disassembly);
    D3DXERR_INVALIDDATA
}

// COM vtable tables — generated from effect.c by vtbl_gen.py
/// effect.c:4520 `static const ID3DXEffectVtbl ID3DXEffect_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ID3DXEffect_Vtbl: ID3DXEffectVtbl = ID3DXEffectVtbl {
    QueryInterface: Some(d3dx_effect_QueryInterface),
    AddRef: Some(d3dx_effect_AddRef),
    Release: Some(d3dx_effect_Release),
    GetDesc: Some(d3dx_effect_GetDesc),
    GetParameterDesc: Some(d3dx_effect_GetParameterDesc),
    GetTechniqueDesc: Some(d3dx_effect_GetTechniqueDesc),
    GetPassDesc: Some(d3dx_effect_GetPassDesc),
    GetFunctionDesc: Some(d3dx_effect_GetFunctionDesc),
    GetParameter: Some(d3dx_effect_GetParameter),
    GetParameterByName: Some(d3dx_effect_GetParameterByName),
    GetParameterBySemantic: Some(d3dx_effect_GetParameterBySemantic),
    GetParameterElement: Some(d3dx_effect_GetParameterElement),
    GetTechnique: Some(d3dx_effect_GetTechnique),
    GetTechniqueByName: Some(d3dx_effect_GetTechniqueByName),
    GetPass: Some(d3dx_effect_GetPass),
    GetPassByName: Some(d3dx_effect_GetPassByName),
    GetFunction: Some(d3dx_effect_GetFunction),
    GetFunctionByName: Some(d3dx_effect_GetFunctionByName),
    GetAnnotation: Some(d3dx_effect_GetAnnotation),
    GetAnnotationByName: Some(d3dx_effect_GetAnnotationByName),
    SetValue: Some(d3dx_effect_SetValue),
    GetValue: Some(d3dx_effect_GetValue),
    SetBool: Some(d3dx_effect_SetBool),
    GetBool: Some(d3dx_effect_GetBool),
    SetBoolArray: Some(d3dx_effect_SetBoolArray),
    GetBoolArray: Some(d3dx_effect_GetBoolArray),
    SetInt: Some(d3dx_effect_SetInt),
    GetInt: Some(d3dx_effect_GetInt),
    SetIntArray: Some(d3dx_effect_SetIntArray),
    GetIntArray: Some(d3dx_effect_GetIntArray),
    SetFloat: Some(d3dx_effect_SetFloat),
    GetFloat: Some(d3dx_effect_GetFloat),
    SetFloatArray: Some(d3dx_effect_SetFloatArray),
    GetFloatArray: Some(d3dx_effect_GetFloatArray),
    SetVector: Some(d3dx_effect_SetVector),
    GetVector: Some(d3dx_effect_GetVector),
    SetVectorArray: Some(d3dx_effect_SetVectorArray),
    GetVectorArray: Some(d3dx_effect_GetVectorArray),
    SetMatrix: Some(d3dx_effect_SetMatrix),
    GetMatrix: Some(d3dx_effect_GetMatrix),
    SetMatrixArray: Some(d3dx_effect_SetMatrixArray),
    GetMatrixArray: Some(d3dx_effect_GetMatrixArray),
    SetMatrixPointerArray: Some(d3dx_effect_SetMatrixPointerArray),
    GetMatrixPointerArray: Some(d3dx_effect_GetMatrixPointerArray),
    SetMatrixTranspose: Some(d3dx_effect_SetMatrixTranspose),
    GetMatrixTranspose: Some(d3dx_effect_GetMatrixTranspose),
    SetMatrixTransposeArray: Some(d3dx_effect_SetMatrixTransposeArray),
    GetMatrixTransposeArray: Some(d3dx_effect_GetMatrixTransposeArray),
    SetMatrixTransposePointerArray: Some(d3dx_effect_SetMatrixTransposePointerArray),
    GetMatrixTransposePointerArray: Some(d3dx_effect_GetMatrixTransposePointerArray),
    SetString: Some(d3dx_effect_SetString),
    GetString: Some(d3dx_effect_GetString),
    SetTexture: Some(d3dx_effect_SetTexture),
    GetTexture: Some(d3dx_effect_GetTexture),
    GetPixelShader: Some(d3dx_effect_GetPixelShader),
    GetVertexShader: Some(d3dx_effect_GetVertexShader),
    SetArrayRange: Some(d3dx_effect_SetArrayRange),
    GetPool: Some(d3dx_effect_GetPool),
    SetTechnique: Some(d3dx_effect_SetTechnique),
    GetCurrentTechnique: Some(d3dx_effect_GetCurrentTechnique),
    ValidateTechnique: Some(d3dx_effect_ValidateTechnique),
    FindNextValidTechnique: Some(d3dx_effect_FindNextValidTechnique),
    IsParameterUsed: Some(d3dx_effect_IsParameterUsed),
    Begin: Some(d3dx_effect_Begin),
    BeginPass: Some(d3dx_effect_BeginPass),
    CommitChanges: Some(d3dx_effect_CommitChanges),
    EndPass: Some(d3dx_effect_EndPass),
    End: Some(d3dx_effect_End),
    GetDevice: Some(d3dx_effect_GetDevice),
    OnLostDevice: Some(d3dx_effect_OnLostDevice),
    OnResetDevice: Some(d3dx_effect_OnResetDevice),
    SetStateManager: Some(d3dx_effect_SetStateManager),
    GetStateManager: Some(d3dx_effect_GetStateManager),
    BeginParameterBlock: Some(d3dx_effect_BeginParameterBlock),
    EndParameterBlock: Some(d3dx_effect_EndParameterBlock),
    ApplyParameterBlock: Some(d3dx_effect_ApplyParameterBlock),
    DeleteParameterBlock: Some(d3dx_effect_DeleteParameterBlock),
    CloneEffect: Some(d3dx_effect_CloneEffect),
    SetRawValue: Some(d3dx_effect_SetRawValue),
};

/// d3dx9_24/25's ID3DXEffect vtable. effect.c's table is `#if D3DX_SDK_VERSION >= 26`
/// DeleteParameterBlock (mid-table, so every later slot shifts) and `>= 27` SetRawValue (the
/// last slot); the 26 cell takes the full table, whose extra trailing slot it never reads.
/// Generated from ID3DXEffect_Vtbl above, index for index, minus those two slots.
#[repr(transparent)]
pub struct ID3DXEffectVtbl_v24([*const core::ffi::c_void; 77]);
// Function addresses only, never written.
unsafe impl Sync for ID3DXEffectVtbl_v24 {}
const _: () = core::assert!(
    core::mem::size_of::<ID3DXEffectVtbl>() == 79 * core::mem::size_of::<*const core::ffi::c_void>()
);
pub static ID3DXEffect_Vtbl_v24: ID3DXEffectVtbl_v24 = ID3DXEffectVtbl_v24([
    d3dx_effect_QueryInterface as *const core::ffi::c_void,
    d3dx_effect_AddRef as *const core::ffi::c_void,
    d3dx_effect_Release as *const core::ffi::c_void,
    d3dx_effect_GetDesc as *const core::ffi::c_void,
    d3dx_effect_GetParameterDesc as *const core::ffi::c_void,
    d3dx_effect_GetTechniqueDesc as *const core::ffi::c_void,
    d3dx_effect_GetPassDesc as *const core::ffi::c_void,
    d3dx_effect_GetFunctionDesc as *const core::ffi::c_void,
    d3dx_effect_GetParameter as *const core::ffi::c_void,
    d3dx_effect_GetParameterByName as *const core::ffi::c_void,
    d3dx_effect_GetParameterBySemantic as *const core::ffi::c_void,
    d3dx_effect_GetParameterElement as *const core::ffi::c_void,
    d3dx_effect_GetTechnique as *const core::ffi::c_void,
    d3dx_effect_GetTechniqueByName as *const core::ffi::c_void,
    d3dx_effect_GetPass as *const core::ffi::c_void,
    d3dx_effect_GetPassByName as *const core::ffi::c_void,
    d3dx_effect_GetFunction as *const core::ffi::c_void,
    d3dx_effect_GetFunctionByName as *const core::ffi::c_void,
    d3dx_effect_GetAnnotation as *const core::ffi::c_void,
    d3dx_effect_GetAnnotationByName as *const core::ffi::c_void,
    d3dx_effect_SetValue as *const core::ffi::c_void,
    d3dx_effect_GetValue as *const core::ffi::c_void,
    d3dx_effect_SetBool as *const core::ffi::c_void,
    d3dx_effect_GetBool as *const core::ffi::c_void,
    d3dx_effect_SetBoolArray as *const core::ffi::c_void,
    d3dx_effect_GetBoolArray as *const core::ffi::c_void,
    d3dx_effect_SetInt as *const core::ffi::c_void,
    d3dx_effect_GetInt as *const core::ffi::c_void,
    d3dx_effect_SetIntArray as *const core::ffi::c_void,
    d3dx_effect_GetIntArray as *const core::ffi::c_void,
    d3dx_effect_SetFloat as *const core::ffi::c_void,
    d3dx_effect_GetFloat as *const core::ffi::c_void,
    d3dx_effect_SetFloatArray as *const core::ffi::c_void,
    d3dx_effect_GetFloatArray as *const core::ffi::c_void,
    d3dx_effect_SetVector as *const core::ffi::c_void,
    d3dx_effect_GetVector as *const core::ffi::c_void,
    d3dx_effect_SetVectorArray as *const core::ffi::c_void,
    d3dx_effect_GetVectorArray as *const core::ffi::c_void,
    d3dx_effect_SetMatrix as *const core::ffi::c_void,
    d3dx_effect_GetMatrix as *const core::ffi::c_void,
    d3dx_effect_SetMatrixArray as *const core::ffi::c_void,
    d3dx_effect_GetMatrixArray as *const core::ffi::c_void,
    d3dx_effect_SetMatrixPointerArray as *const core::ffi::c_void,
    d3dx_effect_GetMatrixPointerArray as *const core::ffi::c_void,
    d3dx_effect_SetMatrixTranspose as *const core::ffi::c_void,
    d3dx_effect_GetMatrixTranspose as *const core::ffi::c_void,
    d3dx_effect_SetMatrixTransposeArray as *const core::ffi::c_void,
    d3dx_effect_GetMatrixTransposeArray as *const core::ffi::c_void,
    d3dx_effect_SetMatrixTransposePointerArray as *const core::ffi::c_void,
    d3dx_effect_GetMatrixTransposePointerArray as *const core::ffi::c_void,
    d3dx_effect_SetString as *const core::ffi::c_void,
    d3dx_effect_GetString as *const core::ffi::c_void,
    d3dx_effect_SetTexture as *const core::ffi::c_void,
    d3dx_effect_GetTexture as *const core::ffi::c_void,
    d3dx_effect_GetPixelShader as *const core::ffi::c_void,
    d3dx_effect_GetVertexShader as *const core::ffi::c_void,
    d3dx_effect_SetArrayRange as *const core::ffi::c_void,
    d3dx_effect_GetPool as *const core::ffi::c_void,
    d3dx_effect_SetTechnique as *const core::ffi::c_void,
    d3dx_effect_GetCurrentTechnique as *const core::ffi::c_void,
    d3dx_effect_ValidateTechnique as *const core::ffi::c_void,
    d3dx_effect_FindNextValidTechnique as *const core::ffi::c_void,
    d3dx_effect_IsParameterUsed as *const core::ffi::c_void,
    d3dx_effect_Begin as *const core::ffi::c_void,
    d3dx_effect_BeginPass as *const core::ffi::c_void,
    d3dx_effect_CommitChanges as *const core::ffi::c_void,
    d3dx_effect_EndPass as *const core::ffi::c_void,
    d3dx_effect_End as *const core::ffi::c_void,
    d3dx_effect_GetDevice as *const core::ffi::c_void,
    d3dx_effect_OnLostDevice as *const core::ffi::c_void,
    d3dx_effect_OnResetDevice as *const core::ffi::c_void,
    d3dx_effect_SetStateManager as *const core::ffi::c_void,
    d3dx_effect_GetStateManager as *const core::ffi::c_void,
    d3dx_effect_BeginParameterBlock as *const core::ffi::c_void,
    d3dx_effect_EndParameterBlock as *const core::ffi::c_void,
    d3dx_effect_ApplyParameterBlock as *const core::ffi::c_void,
    d3dx_effect_CloneEffect as *const core::ffi::c_void,
]);

/// effect.c:5113 `static const ID3DXEffectCompilerVtbl ID3DXEffectCompiler_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ID3DXEffectCompiler_Vtbl: ID3DXEffectCompilerVtbl = ID3DXEffectCompilerVtbl {
    QueryInterface: Some(ID3DXEffectCompilerImpl_QueryInterface),
    AddRef: Some(ID3DXEffectCompilerImpl_AddRef),
    Release: Some(ID3DXEffectCompilerImpl_Release),
    GetDesc: Some(ID3DXEffectCompilerImpl_GetDesc),
    GetParameterDesc: Some(ID3DXEffectCompilerImpl_GetParameterDesc),
    GetTechniqueDesc: Some(ID3DXEffectCompilerImpl_GetTechniqueDesc),
    GetPassDesc: Some(ID3DXEffectCompilerImpl_GetPassDesc),
    GetFunctionDesc: Some(ID3DXEffectCompilerImpl_GetFunctionDesc),
    GetParameter: Some(ID3DXEffectCompilerImpl_GetParameter),
    GetParameterByName: Some(ID3DXEffectCompilerImpl_GetParameterByName),
    GetParameterBySemantic: Some(ID3DXEffectCompilerImpl_GetParameterBySemantic),
    GetParameterElement: Some(ID3DXEffectCompilerImpl_GetParameterElement),
    GetTechnique: Some(ID3DXEffectCompilerImpl_GetTechnique),
    GetTechniqueByName: Some(ID3DXEffectCompilerImpl_GetTechniqueByName),
    GetPass: Some(ID3DXEffectCompilerImpl_GetPass),
    GetPassByName: Some(ID3DXEffectCompilerImpl_GetPassByName),
    GetFunction: Some(ID3DXEffectCompilerImpl_GetFunction),
    GetFunctionByName: Some(ID3DXEffectCompilerImpl_GetFunctionByName),
    GetAnnotation: Some(ID3DXEffectCompilerImpl_GetAnnotation),
    GetAnnotationByName: Some(ID3DXEffectCompilerImpl_GetAnnotationByName),
    SetValue: Some(ID3DXEffectCompilerImpl_SetValue),
    GetValue: Some(ID3DXEffectCompilerImpl_GetValue),
    SetBool: Some(ID3DXEffectCompilerImpl_SetBool),
    GetBool: Some(ID3DXEffectCompilerImpl_GetBool),
    SetBoolArray: Some(ID3DXEffectCompilerImpl_SetBoolArray),
    GetBoolArray: Some(ID3DXEffectCompilerImpl_GetBoolArray),
    SetInt: Some(ID3DXEffectCompilerImpl_SetInt),
    GetInt: Some(ID3DXEffectCompilerImpl_GetInt),
    SetIntArray: Some(ID3DXEffectCompilerImpl_SetIntArray),
    GetIntArray: Some(ID3DXEffectCompilerImpl_GetIntArray),
    SetFloat: Some(ID3DXEffectCompilerImpl_SetFloat),
    GetFloat: Some(ID3DXEffectCompilerImpl_GetFloat),
    SetFloatArray: Some(ID3DXEffectCompilerImpl_SetFloatArray),
    GetFloatArray: Some(ID3DXEffectCompilerImpl_GetFloatArray),
    SetVector: Some(ID3DXEffectCompilerImpl_SetVector),
    GetVector: Some(ID3DXEffectCompilerImpl_GetVector),
    SetVectorArray: Some(ID3DXEffectCompilerImpl_SetVectorArray),
    GetVectorArray: Some(ID3DXEffectCompilerImpl_GetVectorArray),
    SetMatrix: Some(ID3DXEffectCompilerImpl_SetMatrix),
    GetMatrix: Some(ID3DXEffectCompilerImpl_GetMatrix),
    SetMatrixArray: Some(ID3DXEffectCompilerImpl_SetMatrixArray),
    GetMatrixArray: Some(ID3DXEffectCompilerImpl_GetMatrixArray),
    SetMatrixPointerArray: Some(ID3DXEffectCompilerImpl_SetMatrixPointerArray),
    GetMatrixPointerArray: Some(ID3DXEffectCompilerImpl_GetMatrixPointerArray),
    SetMatrixTranspose: Some(ID3DXEffectCompilerImpl_SetMatrixTranspose),
    GetMatrixTranspose: Some(ID3DXEffectCompilerImpl_GetMatrixTranspose),
    SetMatrixTransposeArray: Some(ID3DXEffectCompilerImpl_SetMatrixTransposeArray),
    GetMatrixTransposeArray: Some(ID3DXEffectCompilerImpl_GetMatrixTransposeArray),
    SetMatrixTransposePointerArray: Some(ID3DXEffectCompilerImpl_SetMatrixTransposePointerArray),
    GetMatrixTransposePointerArray: Some(ID3DXEffectCompilerImpl_GetMatrixTransposePointerArray),
    SetString: Some(ID3DXEffectCompilerImpl_SetString),
    GetString: Some(ID3DXEffectCompilerImpl_GetString),
    SetTexture: Some(ID3DXEffectCompilerImpl_SetTexture),
    GetTexture: Some(ID3DXEffectCompilerImpl_GetTexture),
    GetPixelShader: Some(ID3DXEffectCompilerImpl_GetPixelShader),
    GetVertexShader: Some(ID3DXEffectCompilerImpl_GetVertexShader),
    SetArrayRange: Some(ID3DXEffectCompilerImpl_SetArrayRange),
    SetLiteral: Some(ID3DXEffectCompilerImpl_SetLiteral),
    GetLiteral: Some(ID3DXEffectCompilerImpl_GetLiteral),
    CompileEffect: Some(ID3DXEffectCompilerImpl_CompileEffect),
    CompileShader: Some(ID3DXEffectCompilerImpl_CompileShader),
};

/// effect.c:6945 `static const ID3DXEffectPoolVtbl ID3DXEffectPool_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ID3DXEffectPool_Vtbl: ID3DXEffectPoolVtbl = ID3DXEffectPoolVtbl {
    QueryInterface: Some(d3dx_effect_pool_QueryInterface),
    AddRef: Some(d3dx_effect_pool_AddRef),
    Release: Some(d3dx_effect_pool_Release),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2010 Christian Costa
//  * Copyright 2011 Rico Schüller
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// #include <stdbool.h>
// #include <stdio.h>
// #include <assert.h>
//
// #include "d3dx9_private.h"
// #include "d3dcompiler.h"
// #include "winternl.h"
// #include "wine/list.h"
//
// /* Constants for special INT/FLOAT conversation */
// #define INT_FLOAT_MULTI 255.0f
// #define INT_FLOAT_MULTI_INVERSE (1/INT_FLOAT_MULTI)
//
// static const char parameter_magic_string[4] = {'@', '!', '#', '\xFF'};
// static const char parameter_block_magic_string[4] = {'@', '!', '#', '\xFE'};
//
// #define PARAMETER_FLAG_SHARED 1
//
// #define INITIAL_POOL_SIZE 16
// #define INITIAL_PARAM_BLOCK_SIZE 1024
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// enum STATE_CLASS
// {
//     SC_LIGHTENABLE,
//     SC_FVF,
//     SC_LIGHT,
//     SC_MATERIAL,
//     SC_NPATCHMODE,
//     SC_PIXELSHADER,
//     SC_RENDERSTATE,
//     SC_SETSAMPLER,
//     SC_SAMPLERSTATE,
//     SC_TEXTURE,
//     SC_TEXTURESTAGE,
//     SC_TRANSFORM,
//     SC_VERTEXSHADER,
//     SC_SHADERCONST,
//     SC_UNKNOWN,
// };
//
// enum MATERIAL_TYPE
// {
//     MT_DIFFUSE,
//     MT_AMBIENT,
//     MT_SPECULAR,
//     MT_EMISSIVE,
//     MT_POWER,
// };
//
// enum LIGHT_TYPE
// {
//     LT_TYPE,
//     LT_DIFFUSE,
//     LT_SPECULAR,
//     LT_AMBIENT,
//     LT_POSITION,
//     LT_DIRECTION,
//     LT_RANGE,
//     LT_FALLOFF,
//     LT_ATTENUATION0,
//     LT_ATTENUATION1,
//     LT_ATTENUATION2,
//     LT_THETA,
//     LT_PHI,
// };
//
// enum SHADER_CONSTANT_TYPE
// {
//     SCT_VSFLOAT,
//     SCT_VSBOOL,
//     SCT_VSINT,
//     SCT_PSFLOAT,
//     SCT_PSBOOL,
//     SCT_PSINT,
// };
//
// enum STATE_TYPE
// {
//     ST_CONSTANT,
//     ST_PARAMETER,
//     ST_FXLC,
//     ST_ARRAY_SELECTOR,
// };
//
// struct d3dx_object
// {
//     unsigned int size;
//     void *data;
//     struct d3dx_parameter *param;
//     BOOL creation_failed;
// };
//
// struct d3dx_state
// {
//     unsigned int operation;
//     unsigned int index;
//     enum STATE_TYPE type;
//     struct d3dx_parameter parameter;
//     struct d3dx_parameter *referenced_param;
// };
//
// struct d3dx_sampler
// {
//     UINT state_count;
//     struct d3dx_state *states;
// };
//
// struct d3dx_pass
// {
//     char *name;
//     unsigned int state_count;
//     unsigned int annotation_count;
//
//     struct d3dx_state *states;
//     struct d3dx_parameter *annotations;
//
//     ULONG64 update_version;
// };
//
// struct d3dx_technique
// {
//     char *name;
//     unsigned int pass_count;
//     unsigned int annotation_count;
//
//     struct d3dx_parameter *annotations;
//     struct d3dx_pass *passes;
//
//     struct IDirect3DStateBlock9 *saved_state;
// };
//
// struct d3dx_parameter_block
// {
//     char magic_string[ARRAY_SIZE(parameter_block_magic_string)];
//     struct d3dx_effect *effect;
//     struct list entry;
//     size_t size;
//     size_t offset;
//     BYTE *buffer;
// };
//
// struct d3dx_recorded_parameter
// {
//     struct d3dx_parameter *param;
//     unsigned int bytes;
// };
//
// struct d3dx_effect
// {
//     ID3DXEffect ID3DXEffect_iface;
//     LONG ref;
//
//     unsigned int technique_count;
//     unsigned int object_count;
//     struct d3dx_technique *techniques;
//     struct d3dx_object *objects;
//     DWORD flags;
//
//     struct d3dx_parameters_store params;
//
//     struct ID3DXEffectStateManager *manager;
//     struct IDirect3DDevice9 *device;
//     struct d3dx_effect_pool *pool;
//     struct d3dx_technique *active_technique;
//     struct d3dx_pass *active_pass;
//     BOOL started;
//     DWORD begin_flags;
//     ULONG64 version_counter;
//
//     D3DLIGHT9 current_light[8];
//     unsigned int light_updated;
//     D3DMATERIAL9 current_material;
//     BOOL material_updated;
//
//     struct list parameter_block_list;
//     struct d3dx_parameter_block *current_parameter_block;
//
//     char *source;
//     SIZE_T source_size;
//     char *skip_constants_string;
// };
//
// #define INITIAL_SHARED_DATA_SIZE 4
//
// struct d3dx_effect_pool
// {
//     ID3DXEffectPool ID3DXEffectPool_iface;
//     LONG refcount;
//
//     struct d3dx_shared_data *shared_data;
//     unsigned int size;
//
//     ULONG64 version_counter;
// };
//
// struct ID3DXEffectCompilerImpl
// {
//     ID3DXEffectCompiler ID3DXEffectCompiler_iface;
//     LONG ref;
// };
//
// static HRESULT d3dx9_effect_init_from_binary(struct d3dx_effect *effect,
//         struct IDirect3DDevice9 *device, const char *data, SIZE_T data_size,
//         unsigned int flags, struct ID3DXEffectPool *pool, const char *skip_constants_string);
// static HRESULT d3dx_parse_state(struct d3dx_effect *effect, struct d3dx_state *state,
//         const char *data, const char **ptr);
// static void free_parameter(struct d3dx_parameter *param, BOOL element, BOOL child);
//
// typedef BOOL (*walk_parameter_dep_func)(void *data, struct d3dx_parameter *param);
//
// static const struct
// {
//     enum STATE_CLASS class;
//     UINT op;
//     const char *name;
// }
// state_table[] =
// {
//     /* Render states */
//     {SC_RENDERSTATE, D3DRS_ZENABLE, "D3DRS_ZENABLE"}, /* 0x0 */
//     {SC_RENDERSTATE, D3DRS_FILLMODE, "D3DRS_FILLMODE"},
//     {SC_RENDERSTATE, D3DRS_SHADEMODE, "D3DRS_SHADEMODE"},
//     {SC_RENDERSTATE, D3DRS_ZWRITEENABLE, "D3DRS_ZWRITEENABLE"},
//     {SC_RENDERSTATE, D3DRS_ALPHATESTENABLE, "D3DRS_ALPHATESTENABLE"},
//     {SC_RENDERSTATE, D3DRS_LASTPIXEL, "D3DRS_LASTPIXEL"},
//     {SC_RENDERSTATE, D3DRS_SRCBLEND, "D3DRS_SRCBLEND"},
//     {SC_RENDERSTATE, D3DRS_DESTBLEND, "D3DRS_DESTBLEND"},
//     {SC_RENDERSTATE, D3DRS_CULLMODE, "D3DRS_CULLMODE"},
//     {SC_RENDERSTATE, D3DRS_ZFUNC, "D3DRS_ZFUNC"},
//     {SC_RENDERSTATE, D3DRS_ALPHAREF, "D3DRS_ALPHAREF"},
//     {SC_RENDERSTATE, D3DRS_ALPHAFUNC, "D3DRS_ALPHAFUNC"},
//     {SC_RENDERSTATE, D3DRS_DITHERENABLE, "D3DRS_DITHERENABLE"},
//     {SC_RENDERSTATE, D3DRS_ALPHABLENDENABLE, "D3DRS_ALPHABLENDENABLE"},
//     {SC_RENDERSTATE, D3DRS_FOGENABLE, "D3DRS_FOGENABLE"},
//     {SC_RENDERSTATE, D3DRS_SPECULARENABLE, "D3DRS_SPECULARENABLE"},
//     {SC_RENDERSTATE, D3DRS_FOGCOLOR, "D3DRS_FOGCOLOR"}, /* 0x10 */
//     {SC_RENDERSTATE, D3DRS_FOGTABLEMODE, "D3DRS_FOGTABLEMODE"},
//     {SC_RENDERSTATE, D3DRS_FOGSTART, "D3DRS_FOGSTART"},
//     {SC_RENDERSTATE, D3DRS_FOGEND, "D3DRS_FOGEND"},
//     {SC_RENDERSTATE, D3DRS_FOGDENSITY, "D3DRS_FOGDENSITY"},
//     {SC_RENDERSTATE, D3DRS_RANGEFOGENABLE, "D3DRS_RANGEFOGENABLE"},
//     {SC_RENDERSTATE, D3DRS_STENCILENABLE, "D3DRS_STENCILENABLE"},
//     {SC_RENDERSTATE, D3DRS_STENCILFAIL, "D3DRS_STENCILFAIL"},
//     {SC_RENDERSTATE, D3DRS_STENCILZFAIL, "D3DRS_STENCILZFAIL"},
//     {SC_RENDERSTATE, D3DRS_STENCILPASS, "D3DRS_STENCILPASS"},
//     {SC_RENDERSTATE, D3DRS_STENCILFUNC, "D3DRS_STENCILFUNC"},
//     {SC_RENDERSTATE, D3DRS_STENCILREF, "D3DRS_STENCILREF"},
//     {SC_RENDERSTATE, D3DRS_STENCILMASK, "D3DRS_STENCILMASK"},
//     {SC_RENDERSTATE, D3DRS_STENCILWRITEMASK, "D3DRS_STENCILWRITEMASK"},
//     {SC_RENDERSTATE, D3DRS_TEXTUREFACTOR, "D3DRS_TEXTUREFACTOR"},
//     {SC_RENDERSTATE, D3DRS_WRAP0, "D3DRS_WRAP0"},
//     {SC_RENDERSTATE, D3DRS_WRAP1, "D3DRS_WRAP1"}, /* 0x20 */
//     {SC_RENDERSTATE, D3DRS_WRAP2, "D3DRS_WRAP2"},
//     {SC_RENDERSTATE, D3DRS_WRAP3, "D3DRS_WRAP3"},
//     {SC_RENDERSTATE, D3DRS_WRAP4, "D3DRS_WRAP4"},
//     {SC_RENDERSTATE, D3DRS_WRAP5, "D3DRS_WRAP5"},
//     {SC_RENDERSTATE, D3DRS_WRAP6, "D3DRS_WRAP6"},
//     {SC_RENDERSTATE, D3DRS_WRAP7, "D3DRS_WRAP7"},
//     {SC_RENDERSTATE, D3DRS_WRAP8, "D3DRS_WRAP8"},
//     {SC_RENDERSTATE, D3DRS_WRAP9, "D3DRS_WRAP9"},
//     {SC_RENDERSTATE, D3DRS_WRAP10, "D3DRS_WRAP10"},
//     {SC_RENDERSTATE, D3DRS_WRAP11, "D3DRS_WRAP11"},
//     {SC_RENDERSTATE, D3DRS_WRAP12, "D3DRS_WRAP12"},
//     {SC_RENDERSTATE, D3DRS_WRAP13, "D3DRS_WRAP13"},
//     {SC_RENDERSTATE, D3DRS_WRAP14, "D3DRS_WRAP14"},
//     {SC_RENDERSTATE, D3DRS_WRAP15, "D3DRS_WRAP15"},
//     {SC_RENDERSTATE, D3DRS_CLIPPING, "D3DRS_CLIPPING"},
//     {SC_RENDERSTATE, D3DRS_LIGHTING, "D3DRS_LIGHTING"}, /* 0x30 */
//     {SC_RENDERSTATE, D3DRS_AMBIENT, "D3DRS_AMBIENT"},
//     {SC_RENDERSTATE, D3DRS_FOGVERTEXMODE, "D3DRS_FOGVERTEXMODE"},
//     {SC_RENDERSTATE, D3DRS_COLORVERTEX, "D3DRS_COLORVERTEX"},
//     {SC_RENDERSTATE, D3DRS_LOCALVIEWER, "D3DRS_LOCALVIEWER"},
//     {SC_RENDERSTATE, D3DRS_NORMALIZENORMALS, "D3DRS_NORMALIZENORMALS"},
//     {SC_RENDERSTATE, D3DRS_DIFFUSEMATERIALSOURCE, "D3DRS_DIFFUSEMATERIALSOURCE"},
//     {SC_RENDERSTATE, D3DRS_SPECULARMATERIALSOURCE, "D3DRS_SPECULARMATERIALSOURCE"},
//     {SC_RENDERSTATE, D3DRS_AMBIENTMATERIALSOURCE, "D3DRS_AMBIENTMATERIALSOURCE"},
//     {SC_RENDERSTATE, D3DRS_EMISSIVEMATERIALSOURCE, "D3DRS_EMISSIVEMATERIALSOURCE"},
//     {SC_RENDERSTATE, D3DRS_VERTEXBLEND, "D3DRS_VERTEXBLEND"},
//     {SC_RENDERSTATE, D3DRS_CLIPPLANEENABLE, "D3DRS_CLIPPLANEENABLE"},
//     {SC_RENDERSTATE, D3DRS_POINTSIZE, "D3DRS_POINTSIZE"},
//     {SC_RENDERSTATE, D3DRS_POINTSIZE_MIN, "D3DRS_POINTSIZE_MIN"},
//     {SC_RENDERSTATE, D3DRS_POINTSIZE_MAX, "D3DRS_POINTSIZE_MAX"},
//     {SC_RENDERSTATE, D3DRS_POINTSPRITEENABLE, "D3DRS_POINTSPRITEENABLE"},
//     {SC_RENDERSTATE, D3DRS_POINTSCALEENABLE, "D3DRS_POINTSCALEENABLE"}, /* 0x40 */
//     {SC_RENDERSTATE, D3DRS_POINTSCALE_A, "D3DRS_POINTSCALE_A"},
//     {SC_RENDERSTATE, D3DRS_POINTSCALE_B, "D3DRS_POINTSCALE_B"},
//     {SC_RENDERSTATE, D3DRS_POINTSCALE_C, "D3DRS_POINTSCALE_C"},
//     {SC_RENDERSTATE, D3DRS_MULTISAMPLEANTIALIAS, "D3DRS_MULTISAMPLEANTIALIAS"},
//     {SC_RENDERSTATE, D3DRS_MULTISAMPLEMASK, "D3DRS_MULTISAMPLEMASK"},
//     {SC_RENDERSTATE, D3DRS_PATCHEDGESTYLE, "D3DRS_PATCHEDGESTYLE"},
//     {SC_RENDERSTATE, D3DRS_DEBUGMONITORTOKEN, "D3DRS_DEBUGMONITORTOKEN"},
//     {SC_RENDERSTATE, D3DRS_INDEXEDVERTEXBLENDENABLE, "D3DRS_INDEXEDVERTEXBLENDENABLE"},
//     {SC_RENDERSTATE, D3DRS_COLORWRITEENABLE, "D3DRS_COLORWRITEENABLE"},
//     {SC_RENDERSTATE, D3DRS_TWEENFACTOR, "D3DRS_TWEENFACTOR"},
//     {SC_RENDERSTATE, D3DRS_BLENDOP, "D3DRS_BLENDOP"},
//     {SC_RENDERSTATE, D3DRS_POSITIONDEGREE, "D3DRS_POSITIONDEGREE"},
//     {SC_RENDERSTATE, D3DRS_NORMALDEGREE, "D3DRS_NORMALDEGREE"},
//     {SC_RENDERSTATE, D3DRS_SCISSORTESTENABLE, "D3DRS_SCISSORTESTENABLE"},
//     {SC_RENDERSTATE, D3DRS_SLOPESCALEDEPTHBIAS, "D3DRS_SLOPESCALEDEPTHBIAS"},
//     {SC_RENDERSTATE, D3DRS_ANTIALIASEDLINEENABLE, "D3DRS_ANTIALIASEDLINEENABLE"}, /* 0x50 */
//     {SC_RENDERSTATE, D3DRS_MINTESSELLATIONLEVEL, "D3DRS_MINTESSELLATIONLEVEL"},
//     {SC_RENDERSTATE, D3DRS_MAXTESSELLATIONLEVEL, "D3DRS_MAXTESSELLATIONLEVEL"},
//     {SC_RENDERSTATE, D3DRS_ADAPTIVETESS_X, "D3DRS_ADAPTIVETESS_X"},
//     {SC_RENDERSTATE, D3DRS_ADAPTIVETESS_Y, "D3DRS_ADAPTIVETESS_Y"},
//     {SC_RENDERSTATE, D3DRS_ADAPTIVETESS_Z, "D3DRS_ADAPTIVETESS_Z"},
//     {SC_RENDERSTATE, D3DRS_ADAPTIVETESS_W, "D3DRS_ADAPTIVETESS_W"},
//     {SC_RENDERSTATE, D3DRS_ENABLEADAPTIVETESSELLATION, "D3DRS_ENABLEADAPTIVETESSELLATION"},
//     {SC_RENDERSTATE, D3DRS_TWOSIDEDSTENCILMODE, "D3DRS_TWOSIDEDSTENCILMODE"},
//     {SC_RENDERSTATE, D3DRS_CCW_STENCILFAIL, "D3DRS_CCW_STENCILFAIL"},
//     {SC_RENDERSTATE, D3DRS_CCW_STENCILZFAIL, "D3DRS_CCW_STENCILZFAIL"},
//     {SC_RENDERSTATE, D3DRS_CCW_STENCILPASS, "D3DRS_CCW_STENCILPASS"},
//     {SC_RENDERSTATE, D3DRS_CCW_STENCILFUNC, "D3DRS_CCW_STENCILFUNC"},
//     {SC_RENDERSTATE, D3DRS_COLORWRITEENABLE1, "D3DRS_COLORWRITEENABLE1"},
//     {SC_RENDERSTATE, D3DRS_COLORWRITEENABLE2, "D3DRS_COLORWRITEENABLE2"},
//     {SC_RENDERSTATE, D3DRS_COLORWRITEENABLE3, "D3DRS_COLORWRITEENABLE3"},
//     {SC_RENDERSTATE, D3DRS_BLENDFACTOR, "D3DRS_BLENDFACTOR"}, /* 0x60 */
//     {SC_RENDERSTATE, D3DRS_SRGBWRITEENABLE, "D3DRS_SRGBWRITEENABLE"},
//     {SC_RENDERSTATE, D3DRS_DEPTHBIAS, "D3DRS_DEPTHBIAS"},
//     {SC_RENDERSTATE, D3DRS_SEPARATEALPHABLENDENABLE, "D3DRS_SEPARATEALPHABLENDENABLE"},
//     {SC_RENDERSTATE, D3DRS_SRCBLENDALPHA, "D3DRS_SRCBLENDALPHA"},
//     {SC_RENDERSTATE, D3DRS_DESTBLENDALPHA, "D3DRS_DESTBLENDALPHA"},
//     {SC_RENDERSTATE, D3DRS_BLENDOPALPHA, "D3DRS_BLENDOPALPHA"},
//     /* Texture stages */
//     {SC_TEXTURESTAGE, D3DTSS_COLOROP, "D3DTSS_COLOROP"},
//     {SC_TEXTURESTAGE, D3DTSS_COLORARG0, "D3DTSS_COLORARG0"},
//     {SC_TEXTURESTAGE, D3DTSS_COLORARG1, "D3DTSS_COLORARG1"},
//     {SC_TEXTURESTAGE, D3DTSS_COLORARG2, "D3DTSS_COLORARG2"},
//     {SC_TEXTURESTAGE, D3DTSS_ALPHAOP, "D3DTSS_ALPHAOP"},
//     {SC_TEXTURESTAGE, D3DTSS_ALPHAARG0, "D3DTSS_ALPHAARG0"},
//     {SC_TEXTURESTAGE, D3DTSS_ALPHAARG1, "D3DTSS_ALPHAARG1"},
//     {SC_TEXTURESTAGE, D3DTSS_ALPHAARG2, "D3DTSS_ALPHAARG2"},
//     {SC_TEXTURESTAGE, D3DTSS_RESULTARG, "D3DTSS_RESULTARG"},
//     {SC_TEXTURESTAGE, D3DTSS_BUMPENVMAT00, "D3DTSS_BUMPENVMAT00"}, /* 0x70 */
//     {SC_TEXTURESTAGE, D3DTSS_BUMPENVMAT01, "D3DTSS_BUMPENVMAT01"},
//     {SC_TEXTURESTAGE, D3DTSS_BUMPENVMAT10, "D3DTSS_BUMPENVMAT10"},
//     {SC_TEXTURESTAGE, D3DTSS_BUMPENVMAT11, "D3DTSS_BUMPENVMAT11"},
//     {SC_TEXTURESTAGE, D3DTSS_TEXCOORDINDEX, "D3DTSS_TEXCOORDINDEX"},
//     {SC_TEXTURESTAGE, D3DTSS_BUMPENVLSCALE, "D3DTSS_BUMPENVLSCALE"},
//     {SC_TEXTURESTAGE, D3DTSS_BUMPENVLOFFSET, "D3DTSS_BUMPENVLOFFSET"},
//     {SC_TEXTURESTAGE, D3DTSS_TEXTURETRANSFORMFLAGS, "D3DTSS_TEXTURETRANSFORMFLAGS"},
//     {SC_TEXTURESTAGE, D3DTSS_CONSTANT, "D3DTSS_CONSTANT"},
//     /* NPatchMode */
//     {SC_NPATCHMODE, 0, "NPatchMode"},
//     /* FVF */
//     {SC_FVF, 0, "FVF"},
//     /* Transform */
//     {SC_TRANSFORM, D3DTS_PROJECTION, "D3DTS_PROJECTION"},
//     {SC_TRANSFORM, D3DTS_VIEW, "D3DTS_VIEW"},
//     {SC_TRANSFORM, D3DTS_WORLD, "D3DTS_WORLD"},
//     {SC_TRANSFORM, D3DTS_TEXTURE0, "D3DTS_TEXTURE0"},
//     /* Material */
//     {SC_MATERIAL, MT_DIFFUSE, "MaterialDiffuse"},
//     {SC_MATERIAL, MT_AMBIENT, "MaterialAmbient"}, /* 0x80 */
//     {SC_MATERIAL, MT_SPECULAR, "MaterialSpecular"},
//     {SC_MATERIAL, MT_EMISSIVE, "MaterialEmissive"},
//     {SC_MATERIAL, MT_POWER, "MaterialPower"},
//     /* Light */
//     {SC_LIGHT, LT_TYPE, "LightType"},
//     {SC_LIGHT, LT_DIFFUSE, "LightDiffuse"},
//     {SC_LIGHT, LT_SPECULAR, "LightSpecular"},
//     {SC_LIGHT, LT_AMBIENT, "LightAmbient"},
//     {SC_LIGHT, LT_POSITION, "LightPosition"},
//     {SC_LIGHT, LT_DIRECTION, "LightDirection"},
//     {SC_LIGHT, LT_RANGE, "LightRange"},
//     {SC_LIGHT, LT_FALLOFF, "LightFallOff"},
//     {SC_LIGHT, LT_ATTENUATION0, "LightAttenuation0"},
//     {SC_LIGHT, LT_ATTENUATION1, "LightAttenuation1"},
//     {SC_LIGHT, LT_ATTENUATION2, "LightAttenuation2"},
//     {SC_LIGHT, LT_THETA, "LightTheta"},
//     {SC_LIGHT, LT_PHI, "LightPhi"}, /* 0x90 */
//     /* Lightenable */
//     {SC_LIGHTENABLE, 0, "LightEnable"},
//     /* Vertexshader */
//     {SC_VERTEXSHADER, 0, "Vertexshader"},
//     /* Pixelshader */
//     {SC_PIXELSHADER, 0, "Pixelshader"},
//     /* Shader constants */
//     {SC_SHADERCONST, SCT_VSFLOAT, "VertexShaderConstantF"},
//     {SC_SHADERCONST, SCT_VSBOOL, "VertexShaderConstantB"},
//     {SC_SHADERCONST, SCT_VSINT, "VertexShaderConstantI"},
//     {SC_SHADERCONST, SCT_VSFLOAT, "VertexShaderConstant"},
//     {SC_SHADERCONST, SCT_VSFLOAT, "VertexShaderConstant1"},
//     {SC_SHADERCONST, SCT_VSFLOAT, "VertexShaderConstant2"},
//     {SC_SHADERCONST, SCT_VSFLOAT, "VertexShaderConstant3"},
//     {SC_SHADERCONST, SCT_VSFLOAT, "VertexShaderConstant4"},
//     {SC_SHADERCONST, SCT_PSFLOAT, "PixelShaderConstantF"},
//     {SC_SHADERCONST, SCT_PSBOOL, "PixelShaderConstantB"},
//     {SC_SHADERCONST, SCT_PSINT, "PixelShaderConstantI"},
//     {SC_SHADERCONST, SCT_PSFLOAT, "PixelShaderConstant"},
//     {SC_SHADERCONST, SCT_PSFLOAT, "PixelShaderConstant1"}, /* 0xa0 */
//     {SC_SHADERCONST, SCT_PSFLOAT, "PixelShaderConstant2"},
//     {SC_SHADERCONST, SCT_PSFLOAT, "PixelShaderConstant3"},
//     {SC_SHADERCONST, SCT_PSFLOAT, "PixelShaderConstant4"},
//     /* Texture */
//     {SC_TEXTURE, 0, "Texture"},
//     /* Sampler states */
//     {SC_SAMPLERSTATE, D3DSAMP_ADDRESSU, "AddressU"},
//     {SC_SAMPLERSTATE, D3DSAMP_ADDRESSV, "AddressV"},
//     {SC_SAMPLERSTATE, D3DSAMP_ADDRESSW, "AddressW"},
//     {SC_SAMPLERSTATE, D3DSAMP_BORDERCOLOR, "BorderColor"},
//     {SC_SAMPLERSTATE, D3DSAMP_MAGFILTER, "MagFilter"},
//     {SC_SAMPLERSTATE, D3DSAMP_MINFILTER, "MinFilter"},
//     {SC_SAMPLERSTATE, D3DSAMP_MIPFILTER, "MipFilter"},
//     {SC_SAMPLERSTATE, D3DSAMP_MIPMAPLODBIAS, "MipMapLodBias"},
//     {SC_SAMPLERSTATE, D3DSAMP_MAXMIPLEVEL, "MaxMipLevel"},
//     {SC_SAMPLERSTATE, D3DSAMP_MAXANISOTROPY, "MaxAnisotropy"},
//     {SC_SAMPLERSTATE, D3DSAMP_SRGBTEXTURE, "SRGBTexture"},
//     {SC_SAMPLERSTATE, D3DSAMP_ELEMENTINDEX, "ElementIndex"}, /* 0xb0 */
//     {SC_SAMPLERSTATE, D3DSAMP_DMAPOFFSET, "DMAPOffset"},
//     /* Set sampler */
//     {SC_SETSAMPLER, 0, "Sampler"},
// };
//
// static inline uint32_t read_u32(const char **ptr)
// {
//     uint32_t u;
//
//     memcpy(&u, *ptr, sizeof(u));
//     *ptr += sizeof(u);
//     return u;
// }
//
// static inline D3DXHANDLE get_parameter_handle(struct d3dx_parameter *parameter)
// {
//     return (D3DXHANDLE)parameter;
// }
//
// static inline D3DXHANDLE get_technique_handle(struct d3dx_technique *technique)
// {
//     return (D3DXHANDLE)technique;
// }
//
// static inline D3DXHANDLE get_pass_handle(struct d3dx_pass *pass)
// {
//     return (D3DXHANDLE)pass;
// }
//
// static struct d3dx_technique *get_technique_by_name(struct d3dx_effect *effect, const char *name)
// {
//     unsigned int i;
//
//     if (!name) return NULL;
//
//     for (i = 0; i < effect->technique_count; ++i)
//     {
//         if (!strcmp(effect->techniques[i].name, name))
//             return &effect->techniques[i];
//     }
//
//     return NULL;
// }
//
// static struct d3dx_technique *get_valid_technique(struct d3dx_effect *effect, D3DXHANDLE technique)
// {
//     unsigned int i;
//
//     for (i = 0; i < effect->technique_count; ++i)
//     {
//         if (get_technique_handle(&effect->techniques[i]) == technique)
//             return &effect->techniques[i];
//     }
//
//     return get_technique_by_name(effect, technique);
// }
//
// static struct d3dx_pass *get_valid_pass(struct d3dx_effect *effect, D3DXHANDLE pass)
// {
//     unsigned int i, k;
//
//     for (i = 0; i < effect->technique_count; ++i)
//     {
//         struct d3dx_technique *technique = &effect->techniques[i];
//
//         for (k = 0; k < technique->pass_count; ++k)
//         {
//             if (get_pass_handle(&technique->passes[k]) == pass)
//                 return &technique->passes[k];
//         }
//     }
//
//     return NULL;
// }
//
// static struct d3dx_parameter *get_valid_parameter(struct d3dx_effect *effect, D3DXHANDLE parameter)
// {
//     struct d3dx_parameter *handle_param = (struct d3dx_parameter *)parameter;
//
//     if (handle_param && !strncmp(handle_param->magic_string, parameter_magic_string,
//             sizeof(parameter_magic_string)))
//         return handle_param;
//
//     return effect->flags & D3DXFX_LARGEADDRESSAWARE ? NULL : get_parameter_by_name(&effect->params, NULL, parameter);
// }
//
// static struct d3dx_parameter_block *get_valid_parameter_block(D3DXHANDLE handle)
// {
//     struct d3dx_parameter_block *block = (struct d3dx_parameter_block *)handle;
//
//     return block && !strncmp(block->magic_string, parameter_block_magic_string,
//             sizeof(parameter_block_magic_string)) ? block : NULL;
// }
//
// static void free_state(struct d3dx_state *state)
// {
//     free_parameter(&state->parameter, FALSE, FALSE);
// }
//
// static void free_object(struct d3dx_object *object)
// {
//     free(object->data);
// }
//
// static void free_sampler(struct d3dx_sampler *sampler)
// {
//     UINT i;
//
//     for (i = 0; i < sampler->state_count; ++i)
//     {
//         free_state(&sampler->states[i]);
//     }
//     free(sampler->states);
// }
//
// static void d3dx_pool_release_shared_parameter(struct d3dx_top_level_parameter *param);
//
// static void free_parameter_object_data(struct d3dx_parameter *param, const void *data, unsigned int bytes)
// {
//     unsigned int i, count;
//
//     if (param->class != D3DXPC_OBJECT)
//         return;
//
//     if (is_param_type_sampler(param->type))
//         count = 1;
//     else
//         count = min(param->element_count ? param->element_count : 1, bytes / sizeof(void *));
//
//     for (i = 0; i < count; ++i)
//     {
//         switch (param->type)
//         {
//             case D3DXPT_STRING:
//                 free(((char **)data)[i]);
//                 break;
//
//             case D3DXPT_TEXTURE:
//             case D3DXPT_TEXTURE1D:
//             case D3DXPT_TEXTURE2D:
//             case D3DXPT_TEXTURE3D:
//             case D3DXPT_TEXTURECUBE:
//             case D3DXPT_PIXELSHADER:
//             case D3DXPT_VERTEXSHADER:
//                 if (((IUnknown **)data)[i])
//                     IUnknown_Release(((IUnknown **)data)[i]);
//                 break;
//
//             case D3DXPT_SAMPLER:
//             case D3DXPT_SAMPLER1D:
//             case D3DXPT_SAMPLER2D:
//             case D3DXPT_SAMPLER3D:
//             case D3DXPT_SAMPLERCUBE:
//                 assert(count == 1);
//                 free_sampler((struct d3dx_sampler *)data);
//                 return;
//
//             default:
//                 FIXME("Unhandled type %s\n", debug_d3dxparameter_type(param->type));
//                 break;
//         }
//     }
// }
//
// static void free_parameter_data(struct d3dx_parameter *param, BOOL child)
// {
//     if (!param->data)
//         return;
//
//     if (!param->element_count)
//         free_parameter_object_data(param, param->data, param->bytes);
//
//     if (!child || is_param_type_sampler(param->type))
//         free(param->data);
// }
//
// static void free_parameter(struct d3dx_parameter *param, BOOL element, BOOL child)
// {
//     unsigned int i;
//
//     TRACE("Free parameter %p, name %s, type %s, element %#x, child %#x.\n", param, param->name,
//             debug_d3dxparameter_type(param->type), element, child);
//
//     if (param->param_eval)
//         d3dx_free_param_eval(param->param_eval);
//
//     if (param->members)
//     {
//         unsigned int count = param->element_count ? param->element_count : param->member_count;
//
//         for (i = 0; i < count; ++i)
//             free_parameter(&param->members[i], param->element_count != 0, TRUE);
//         free(param->members);
//     }
//
//     free(param->full_name);
//     free_parameter_data(param, child);
//
//     /* only the parent has to release name and semantic */
//     if (!element)
//     {
//         free(param->name);
//         free(param->semantic);
//     }
// }
//
// static void free_top_level_parameter(struct d3dx_top_level_parameter *param)
// {
//     if (param->annotations)
//     {
//         unsigned int i;
//
//         for (i = 0; i < param->annotation_count; ++i)
//             free_parameter(&param->annotations[i], FALSE, FALSE);
//         free(param->annotations);
//     }
//     d3dx_pool_release_shared_parameter(param);
//     free_parameter(&param->param, FALSE, FALSE);
// }
//
// static void free_pass(struct d3dx_pass *pass)
// {
//     unsigned int i;
//
//     TRACE("Free pass %p\n", pass);
//
//     if (!pass)
//         return;
//
//     if (pass->annotations)
//     {
//         for (i = 0; i < pass->annotation_count; ++i)
//             free_parameter(&pass->annotations[i], FALSE, FALSE);
//         free(pass->annotations);
//         pass->annotations = NULL;
//     }
//
//     if (pass->states)
//     {
//         for (i = 0; i < pass->state_count; ++i)
//             free_state(&pass->states[i]);
//         free(pass->states);
//         pass->states = NULL;
//     }
//
//     free(pass->name);
//     pass->name = NULL;
// }
//
// static void free_technique(struct d3dx_technique *technique)
// {
//     unsigned int i;
//
//     TRACE("Free technique %p\n", technique);
//
//     if (!technique)
//         return;
//
//     if (technique->saved_state)
//     {
//         IDirect3DStateBlock9_Release(technique->saved_state);
//         technique->saved_state = NULL;
//     }
//
//     if (technique->annotations)
//     {
//         for (i = 0; i < technique->annotation_count; ++i)
//             free_parameter(&technique->annotations[i], FALSE, FALSE);
//         free(technique->annotations);
//         technique->annotations = NULL;
//     }
//
//     if (technique->passes)
//     {
//         for (i = 0; i < technique->pass_count; ++i)
//             free_pass(&technique->passes[i]);
//         free(technique->passes);
//         technique->passes = NULL;
//     }
//
//     free(technique->name);
//     technique->name = NULL;
// }
//
// static unsigned int get_recorded_parameter_size(const struct d3dx_recorded_parameter *record)
// {
//     return sizeof(*record) + record->bytes;
// }
//
// static void free_parameter_block(struct d3dx_parameter_block *block)
// {
//     struct d3dx_recorded_parameter *record;
//
//     if (!block)
//         return;
//
//     record = (struct d3dx_recorded_parameter *)block->buffer;
//     while ((BYTE *)record < block->buffer + block->offset)
//     {
//         free_parameter_object_data(record->param, record + 1, record->bytes);
//         record = (struct d3dx_recorded_parameter *)((BYTE *)record + get_recorded_parameter_size(record));
//     }
//     assert((BYTE *)record == block->buffer + block->offset);
//
//     free(block->buffer);
//     free(block);
// }
//
// static int param_rb_compare(const void *key, const struct wine_rb_entry *entry)
// {
//     const char *name = key;
//     struct d3dx_parameter *param = WINE_RB_ENTRY_VALUE(entry, struct d3dx_parameter, rb_entry);
//
//     return strcmp(name, param->full_name);
// }
//
// HRESULT d3dx_init_parameters_store(struct d3dx_parameters_store *store, unsigned int count)
// {
//     store->count = count;
//     wine_rb_init(&store->tree, param_rb_compare);
//
//     if (store->count && !(store->parameters = calloc(store->count, sizeof(*store->parameters))))
//         return E_OUTOFMEMORY;
//
//     return S_OK;
// }
//
// void d3dx_parameters_store_cleanup(struct d3dx_parameters_store *store)
// {
//     unsigned int i;
//
//     free(store->full_name_tmp);
//
//     if (store->parameters)
//     {
//         for (i = 0; i < store->count; ++i)
//             free_top_level_parameter(&store->parameters[i]);
//         free(store->parameters);
//         store->parameters = NULL;
//     }
// }
//
// static void d3dx_effect_cleanup(struct d3dx_effect *effect)
// {
//     struct d3dx_parameter_block *block, *cursor;
//     ID3DXEffectPool *pool;
//     unsigned int i;
//
//     TRACE("effect %p.\n", effect);
//
//     free_parameter_block(effect->current_parameter_block);
//     LIST_FOR_EACH_ENTRY_SAFE(block, cursor, &effect->parameter_block_list, struct d3dx_parameter_block, entry)
//     {
//         list_remove(&block->entry);
//         free_parameter_block(block);
//     }
//
//     d3dx_parameters_store_cleanup(&effect->params);
//
//     if (effect->techniques)
//     {
//         for (i = 0; i < effect->technique_count; ++i)
//             free_technique(&effect->techniques[i]);
//         free(effect->techniques);
//     }
//
//     if (effect->objects)
//     {
//         for (i = 0; i < effect->object_count; ++i)
//             free_object(&effect->objects[i]);
//         free(effect->objects);
//     }
//
//     if (effect->pool)
//     {
//         pool = &effect->pool->ID3DXEffectPool_iface;
//         pool->lpVtbl->Release(pool);
//     }
//
//     if (effect->manager)
//         IUnknown_Release(effect->manager);
//
//     IDirect3DDevice9_Release(effect->device);
//     free(effect);
// }
//
// static void get_vector(struct d3dx_parameter *param, D3DXVECTOR4 *vector)
// {
//     UINT i;
//
//     for (i = 0; i < 4; ++i)
//     {
//         if (i < param->columns)
//             set_number((FLOAT *)vector + i, D3DXPT_FLOAT, (DWORD *)param->data + i, param->type);
//         else
//             ((FLOAT *)vector)[i] = 0.0f;
//     }
// }
//
// static void set_vector(struct d3dx_parameter *param, const D3DXVECTOR4 *vector, void *dst_data)
// {
//     UINT i;
//
//     for (i = 0; i < param->columns; ++i)
//         set_number((FLOAT *)dst_data + i, param->type, (FLOAT *)vector + i, D3DXPT_FLOAT);
// }
//
// static void get_matrix(struct d3dx_parameter *param, D3DXMATRIX *matrix, BOOL transpose)
// {
//     UINT i, k;
//
//     for (i = 0; i < 4; ++i)
//     {
//         for (k = 0; k < 4; ++k)
//         {
//             FLOAT *tmp = transpose ? (FLOAT *)&matrix->m[k][i] : (FLOAT *)&matrix->m[i][k];
//
//             if ((i < param->rows) && (k < param->columns))
//                 set_number(tmp, D3DXPT_FLOAT, (DWORD *)param->data + i * param->columns + k, param->type);
//             else
//                 *tmp = 0.0f;
//         }
//     }
// }
//
// static void set_matrix(struct d3dx_parameter *param, const D3DXMATRIX *matrix, void *dst_data)
// {
//     UINT i, k;
//
//     if (param->type == D3DXPT_FLOAT)
//     {
//         if (param->columns == 4)
//         {
//             memcpy(dst_data, matrix->m, param->rows * 4 * sizeof(float));
//         }
//         else
//         {
//             for (i = 0; i < param->rows; ++i)
//                 memcpy((float *)dst_data + i * param->columns, matrix->m + i, param->columns * sizeof(float));
//         }
//         return;
//     }
//
//     for (i = 0; i < param->rows; ++i)
//     {
//         for (k = 0; k < param->columns; ++k)
//             set_number((FLOAT *)dst_data + i * param->columns + k, param->type,
//                     &matrix->m[i][k], D3DXPT_FLOAT);
//     }
// }
//
// static void set_matrix_transpose(struct d3dx_parameter *param, const D3DXMATRIX *matrix, void *dst_data)
// {
//     UINT i, k;
//
//     for (i = 0; i < param->rows; ++i)
//     {
//         for (k = 0; k < param->columns; ++k)
//         {
//             set_number((FLOAT *)dst_data + i * param->columns + k, param->type,
//                     &matrix->m[k][i], D3DXPT_FLOAT);
//         }
//     }
// }
//
// static HRESULT set_string(char **param_data, const char *string)
// {
//     free(*param_data);
//     *param_data = strdup(string);
//     if (!*param_data)
//     {
//         ERR("Out of memory.\n");
//         return E_OUTOFMEMORY;
//     }
//     return D3D_OK;
// }
//
// static HRESULT set_value(struct d3dx_parameter *param, const void *data, unsigned int bytes,
//         void *dst_data)
// {
//     unsigned int i, count;
//
//     bytes = min(bytes, param->bytes);
//     count = min(param->element_count ? param->element_count : 1, bytes / sizeof(void *));
//
//     switch (param->type)
//     {
//         case D3DXPT_TEXTURE:
//         case D3DXPT_TEXTURE1D:
//         case D3DXPT_TEXTURE2D:
//         case D3DXPT_TEXTURE3D:
//         case D3DXPT_TEXTURECUBE:
//             for (i = 0; i < count; ++i)
//             {
//                 IUnknown *old_texture = ((IUnknown **)dst_data)[i];
//                 IUnknown *new_texture = ((IUnknown **)data)[i];
//
//                 if (new_texture == old_texture)
//                     continue;
//
//                 if (new_texture)
//                     IUnknown_AddRef(new_texture);
//                 if (old_texture)
//                     IUnknown_Release(old_texture);
//             }
//         /* fallthrough */
//         case D3DXPT_VOID:
//         case D3DXPT_BOOL:
//         case D3DXPT_INT:
//         case D3DXPT_FLOAT:
//             TRACE("Copy %u bytes.\n", bytes);
//             memcpy(dst_data, data, bytes);
//             break;
//
//         case D3DXPT_STRING:
//         {
//             HRESULT hr;
//
//             for (i = 0; i < count; ++i)
//                 if (FAILED(hr = set_string(&((char **)dst_data)[i], ((const char **)data)[i])))
//                     return hr;
//             break;
//         }
//
//         default:
//             FIXME("Unhandled type %s.\n", debug_d3dxparameter_type(param->type));
//             break;
//     }
//
//     return D3D_OK;
// }
//
// static struct d3dx_parameter *get_parameter_element_by_name(struct d3dx_parameters_store *store,
//         struct d3dx_parameter *parameter, const char *name)
// {
//     UINT element;
//     struct d3dx_parameter *temp_parameter;
//     const char *part;
//
//     TRACE("parameter %p, name %s\n", parameter, debugstr_a(name));
//
//     if (!name || !*name) return NULL;
//
//     element = atoi(name);
//     part = strchr(name, ']') + 1;
//
//     /* check for empty [] && element range */
//     if ((part - name) > 1 && parameter->element_count > element)
//     {
//         temp_parameter = &parameter->members[element];
//
//         switch (*part++)
//         {
//             case '.':
//                 return get_parameter_by_name(store, temp_parameter, part);
//
//             case '\0':
//                 TRACE("Returning parameter %p\n", temp_parameter);
//                 return temp_parameter;
//
//             default:
//                 FIXME("Unhandled case \"%c\"\n", *--part);
//                 break;
//         }
//     }
//
//     TRACE("Parameter not found\n");
//     return NULL;
// }
//
// static struct d3dx_parameter *get_annotation_by_name(struct d3dx_effect *effect, unsigned int count,
//         struct d3dx_parameter *annotations, const char *name)
// {
//     UINT i, length;
//     struct d3dx_parameter *temp_parameter;
//     const char *part;
//
//     TRACE("count %u, annotations %p, name %s\n", count, annotations, debugstr_a(name));
//
//     if (!name || !*name) return NULL;
//
//     length = strcspn( name, "[.@" );
//     part = name + length;
//
//     for (i = 0; i < count; ++i)
//     {
//         temp_parameter = &annotations[i];
//
//         if (!strcmp(temp_parameter->name, name))
//         {
//             TRACE("Returning annotation %p\n", temp_parameter);
//             return temp_parameter;
//         }
//         else if (strlen(temp_parameter->name) == length && !strncmp(temp_parameter->name, name, length))
//         {
//             switch (*part++)
//             {
//                 case '.':
//                     return get_parameter_by_name(&effect->params, temp_parameter, part);
//
//                 case '[':
//                     return get_parameter_element_by_name(&effect->params, temp_parameter, part);
//
//                 default:
//                     FIXME("Unhandled case \"%c\"\n", *--part);
//                     break;
//             }
//         }
//     }
//
//     TRACE("Annotation not found\n");
//     return NULL;
// }
//
// struct d3dx_parameter *get_parameter_by_name(struct d3dx_parameters_store *store,
//         struct d3dx_parameter *parameter, const char *name)
// {
//     struct d3dx_parameter *temp_parameter;
//     unsigned int name_len, param_name_len;
//     unsigned int i, count, length;
//     struct wine_rb_entry *entry;
//     unsigned int full_name_size;
//     const char *part;
//     char *full_name;
//
//     TRACE("store %p, parameter %p, name %s.\n", store, parameter, debugstr_a(name));
//
//     if (!name || !*name) return NULL;
//
//     if (!parameter)
//     {
//         if ((entry = wine_rb_get(&store->tree, name)))
//             return WINE_RB_ENTRY_VALUE(entry, struct d3dx_parameter, rb_entry);
//         return NULL;
//     }
//
//     if (parameter->full_name)
//     {
//         name_len = strlen(name);
//         param_name_len = strlen(parameter->full_name);
//         full_name_size = name_len + param_name_len + 2;
//         if (store->full_name_tmp_size < full_name_size)
//         {
//             if (!(full_name = realloc(store->full_name_tmp, full_name_size)))
//             {
//                 ERR("Out of memory.\n");
//                 return NULL;
//             }
//             store->full_name_tmp = full_name;
//             store->full_name_tmp_size = full_name_size;
//         }
//         else
//         {
//             full_name = store->full_name_tmp;
//         }
//         memcpy(full_name, parameter->full_name, param_name_len);
//         full_name[param_name_len] = '.';
//         memcpy(full_name + param_name_len + 1, name, name_len);
//         full_name[param_name_len + 1 + name_len] = 0;
//
//         if ((entry = wine_rb_get(&store->tree, full_name)))
//             return WINE_RB_ENTRY_VALUE(entry, struct d3dx_parameter, rb_entry);
//         return NULL;
//     }
//
//     /* Pass / technique annotations are not stored in the parameters tree,
//      * do a linear search. */
//     count = parameter->member_count;
//
//     length = strcspn( name, "[." );
//     part = name + length;
//
//     for (i = 0; i < count; i++)
//     {
//         temp_parameter = &parameter->members[i];
//
//         if (!strcmp(temp_parameter->name, name))
//         {
//             TRACE("Returning parameter %p\n", temp_parameter);
//             return temp_parameter;
//         }
//         else if (strlen(temp_parameter->name) == length && !strncmp(temp_parameter->name, name, length))
//         {
//             switch (*part++)
//             {
//                 case '.':
//                     return get_parameter_by_name(store, temp_parameter, part);
//
//                 case '[':
//                     return get_parameter_element_by_name(store, temp_parameter, part);
//
//                 default:
//                     FIXME("Unhandled case \"%c\"\n", *--part);
//                     break;
//             }
//         }
//     }
//
//     TRACE("Parameter not found\n");
//     return NULL;
// }
//
// static inline DWORD d3dx9_effect_version(DWORD major, DWORD minor)
// {
//     return (0xfeff0000 | ((major) << 8) | (minor));
// }
//
// static HRESULT d3dx9_get_param_value_ptr(struct d3dx_pass *pass, struct d3dx_state *state,
//         void **param_value, struct d3dx_parameter **out_param,
//         BOOL update_all, BOOL *param_dirty)
// {
//     struct d3dx_parameter *param = &state->parameter;
//
//     *param_value = NULL;
//     *out_param = NULL;
//     *param_dirty = FALSE;
//
//     switch (state->type)
//     {
//         case ST_PARAMETER:
//             param = state->referenced_param;
//             *param_dirty = is_param_dirty(param, pass->update_version);
//             /* fallthrough */
//         case ST_CONSTANT:
//             *out_param = param;
//             *param_value = param->data;
//             return D3D_OK;
//         case ST_ARRAY_SELECTOR:
//         {
//             unsigned int array_idx;
//             static const struct d3dx_parameter array_idx_param =
//                 {"", NULL, NULL, NULL, NULL, D3DXPC_SCALAR, D3DXPT_INT, 1, 1, 0, 0, 0, sizeof(array_idx)};
//             HRESULT hr;
//             struct d3dx_parameter *ref_param, *selected_param;
//
//             if (!param->param_eval)
//             {
//                 FIXME("Preshader structure is null.\n");
//                 return D3DERR_INVALIDCALL;
//             }
//             /* We override with the update_version of the pass because we want
//              * to force index recomputation and check for out of bounds. */
//             if (is_param_eval_input_dirty(param->param_eval, pass->update_version))
//             {
//                 if (FAILED(hr = d3dx_evaluate_parameter(param->param_eval, &array_idx_param, &array_idx)))
//                     return hr;
//             }
//             else
//             {
//                 array_idx = state->index;
//             }
//             ref_param = state->referenced_param;
//             TRACE("Array index %u, stored array index %u, element_count %u.\n", array_idx, state->index,
//                     ref_param->element_count);
//             /* According to the tests, native d3dx handles the case of array index evaluated to -1
//              * in a specific way, always selecting first array element and not returning error. */
//             if (array_idx == ~0u)
//             {
//                 WARN("Array index is -1, setting to 0.\n");
//                 array_idx = 0;
//             }
//
//             if (array_idx >= ref_param->element_count)
//             {
//                 WARN("Computed array index %u is larger than array size %u.\n",
//                         array_idx, ref_param->element_count);
//                 return E_FAIL;
//             }
//             selected_param = &ref_param->members[array_idx];
//             *param_dirty = state->index != array_idx || is_param_dirty(selected_param, pass->update_version);
//             state->index = array_idx;
//
//             *param_value = selected_param->data;
//             *out_param = selected_param;
//             return D3D_OK;
//         }
//         case ST_FXLC:
//             if (param->param_eval)
//             {
//                 *out_param = param;
//                 *param_value = param->data;
//                 /* We check with the update_version of the pass because the
//                  * same preshader might be used by both the vertex and the
//                  * pixel shader (that can happen e.g. for sampler states). */
//                 if (update_all || is_param_eval_input_dirty(param->param_eval, pass->update_version))
//                 {
//                     *param_dirty = TRUE;
//                     return d3dx_evaluate_parameter(param->param_eval, param, *param_value);
//                 }
//                 else
//                     return D3D_OK;
//             }
//             else
//             {
//                 FIXME("No preshader for FXLC parameter.\n");
//                 return D3DERR_INVALIDCALL;
//             }
//     }
//     return E_NOTIMPL;
// }
//
// static unsigned int get_annotation_from_object(struct d3dx_effect *effect, D3DXHANDLE object,
//         struct d3dx_parameter **annotations)
// {
//     struct d3dx_parameter *param = get_valid_parameter(effect, object);
//     struct d3dx_pass *pass = get_valid_pass(effect, object);
//     struct d3dx_technique *technique = get_valid_technique(effect, object);
//
//     if (pass)
//     {
//         *annotations = pass->annotations;
//         return pass->annotation_count;
//     }
//     else if (technique)
//     {
//         *annotations = technique->annotations;
//         return technique->annotation_count;
//     }
//     else if (param)
//     {
//         if (is_top_level_parameter(param))
//         {
//             struct d3dx_top_level_parameter *top_param
//                     = top_level_parameter_from_parameter(param);
//
//             *annotations = top_param->annotations;
//             return top_param->annotation_count;
//         }
//         else
//         {
//             *annotations = NULL;
//             return 0;
//         }
//     }
//     else
//     {
//         FIXME("Functions are not handled, yet!\n");
//         return 0;
//     }
// }
//
// static BOOL walk_parameter_tree(struct d3dx_parameter *param, walk_parameter_dep_func param_func,
//         void *data)
// {
//     unsigned int i;
//     unsigned int member_count;
//
//     if (param_func(data, param))
//         return TRUE;
//
//     member_count = param->element_count ? param->element_count : param->member_count;
//     for (i = 0; i < member_count; ++i)
//     {
//         if (walk_parameter_tree(&param->members[i], param_func, data))
//             return TRUE;
//     }
//     return FALSE;
// }
//
// static ULONG64 *get_version_counter_ptr(struct d3dx_effect *effect)
// {
//     return effect->pool ? &effect->pool->version_counter : &effect->version_counter;
// }
//
// static ULONG64 next_effect_update_version(struct d3dx_effect *effect)
// {
//     return next_update_version(get_version_counter_ptr(effect));
// }
//
// static void *record_parameter(struct d3dx_effect *effect, struct d3dx_parameter *param, unsigned int bytes)
// {
//     struct d3dx_parameter_block *block = effect->current_parameter_block;
//     struct d3dx_recorded_parameter new_record, *record;
//     unsigned int new_size, alloc_size;
//
//     new_record.param = param;
//     new_record.bytes = bytes;
//     new_size = block->offset + get_recorded_parameter_size(&new_record);
//
//     if (new_size > block->size)
//     {
//         BYTE *new_alloc;
//
//         alloc_size = max(block->size * 2, max(new_size, INITIAL_PARAM_BLOCK_SIZE));
//         new_alloc = realloc(block->buffer, alloc_size);
//         if (!new_alloc)
//         {
//             ERR("Out of memory.\n");
//             return param->data;
//         }
//         /* Data update functions may want to free some references upon setting value. */
//         memset(new_alloc + block->size, 0, alloc_size - block->size);
//
//         block->size = alloc_size;
//         block->buffer = new_alloc;
//     }
//     record = (struct d3dx_recorded_parameter *)(block->buffer + block->offset);
//     *record = new_record;
//     block->offset = new_size;
//     return record + 1;
// }
//
// static void set_dirty(struct d3dx_parameter *param)
// {
//     struct d3dx_top_level_parameter *top_param = param->top_level_param;
//     struct d3dx_shared_data *shared_data;
//     ULONG64 new_update_version;
//
//     /* This is true for annotations. */
//     if (!top_param)
//         return;
//
//     new_update_version = next_update_version(top_param->version_counter);
//     if ((shared_data = top_param->shared_data))
//         shared_data->update_version = new_update_version;
//     else
//         top_param->update_version = new_update_version;
// }
//
// static void *param_get_data_and_dirtify(struct d3dx_effect *effect, struct d3dx_parameter *param,
//         unsigned int bytes, BOOL value_changed)
// {
//     assert(bytes <= param->bytes);
//
//     if (value_changed && !effect->current_parameter_block)
//         set_dirty(param);
//
//     return effect->current_parameter_block ? record_parameter(effect, param, bytes) : param->data;
// }
//
// static void d3dx9_set_light_parameter(enum LIGHT_TYPE op, D3DLIGHT9 *light, void *value)
// {
//     static const struct
//     {
//         unsigned int offset;
//         const char *name;
//     }
//     light_tbl[] =
//     {
//         {FIELD_OFFSET(D3DLIGHT9, Type),         "LC_TYPE"},
//         {FIELD_OFFSET(D3DLIGHT9, Diffuse),      "LT_DIFFUSE"},
//         {FIELD_OFFSET(D3DLIGHT9, Specular),     "LT_SPECULAR"},
//         {FIELD_OFFSET(D3DLIGHT9, Ambient),      "LT_AMBIENT"},
//         {FIELD_OFFSET(D3DLIGHT9, Position),     "LT_POSITION"},
//         {FIELD_OFFSET(D3DLIGHT9, Direction),    "LT_DIRECTION"},
//         {FIELD_OFFSET(D3DLIGHT9, Range),        "LT_RANGE"},
//         {FIELD_OFFSET(D3DLIGHT9, Falloff),      "LT_FALLOFF"},
//         {FIELD_OFFSET(D3DLIGHT9, Attenuation0), "LT_ATTENUATION0"},
//         {FIELD_OFFSET(D3DLIGHT9, Attenuation1), "LT_ATTENUATION1"},
//         {FIELD_OFFSET(D3DLIGHT9, Attenuation2), "LT_ATTENUATION2"},
//         {FIELD_OFFSET(D3DLIGHT9, Theta),        "LT_THETA"},
//         {FIELD_OFFSET(D3DLIGHT9, Phi),          "LT_PHI"}
//     };
//     switch (op)
//     {
//         case LT_TYPE:
//             TRACE("LT_TYPE %u.\n", *(D3DLIGHTTYPE *)value);
//             light->Type = *(D3DLIGHTTYPE *)value;
//             break;
//         case LT_DIFFUSE:
//         case LT_SPECULAR:
//         case LT_AMBIENT:
//         {
//             D3DCOLORVALUE c = *(D3DCOLORVALUE *)value;
//
//             TRACE("%s (%.8e %.8e %.8e %.8e).\n", light_tbl[op].name, c.r, c.g, c.b, c.a);
//             *(D3DCOLORVALUE *)((BYTE *)light + light_tbl[op].offset) = c;
//             break;
//         }
//         case LT_POSITION:
//         case LT_DIRECTION:
//         {
//             D3DVECTOR v = *(D3DVECTOR *)value;
//
//             TRACE("%s (%.8e %.8e %.8e).\n", light_tbl[op].name, v.x, v.y, v.z);
//             *(D3DVECTOR *)((BYTE *)light + light_tbl[op].offset) = v;
//             break;
//         }
//         case LT_RANGE:
//         case LT_FALLOFF:
//         case LT_ATTENUATION0:
//         case LT_ATTENUATION1:
//         case LT_ATTENUATION2:
//         case LT_THETA:
//         case LT_PHI:
//         {
//             float v = *(float *)value;
//             TRACE("%s %.8e.\n", light_tbl[op].name, v);
//             *(float *)((BYTE *)light + light_tbl[op].offset) = v;
//             break;
//         }
//         default:
//             WARN("Unknown light parameter %u.\n", op);
//             break;
//     }
// }
//
// static void d3dx9_set_material_parameter(enum MATERIAL_TYPE op, D3DMATERIAL9 *material, void *value)
// {
//     static const struct
//     {
//         unsigned int offset;
//         const char *name;
//     }
//     material_tbl[] =
//     {
//         {FIELD_OFFSET(D3DMATERIAL9, Diffuse),  "MT_DIFFUSE"},
//         {FIELD_OFFSET(D3DMATERIAL9, Ambient),  "MT_AMBIENT"},
//         {FIELD_OFFSET(D3DMATERIAL9, Specular), "MT_SPECULAR"},
//         {FIELD_OFFSET(D3DMATERIAL9, Emissive), "MT_EMISSIVE"},
//         {FIELD_OFFSET(D3DMATERIAL9, Power),    "MT_POWER"}
//     };
//
//     switch (op)
//     {
//         case MT_POWER:
//         {
//             float v = *(float *)value;
//
//             TRACE("%s %.8e.\n", material_tbl[op].name, v);
//             material->Power = v;
//             break;
//         }
//         case MT_DIFFUSE:
//         case MT_AMBIENT:
//         case MT_SPECULAR:
//         case MT_EMISSIVE:
//         {
//             D3DCOLORVALUE c = *(D3DCOLORVALUE *)value;
//
//             TRACE("%s, value (%.8e %.8e %.8e %.8e).\n", material_tbl[op].name, c.r, c.g, c.b, c.a);
//             *(D3DCOLORVALUE *)((BYTE *)material + material_tbl[op].offset) = c;
//             break;
//         }
//         default:
//             WARN("Unknown material parameter %u.\n", op);
//             break;
//     }
// }
//
// static HRESULT d3dx_set_shader_const_state(struct d3dx_effect *effect, enum SHADER_CONSTANT_TYPE op, UINT index,
//         struct d3dx_parameter *param, void *value_ptr)
// {
//     static const struct
//     {
//         D3DXPARAMETER_TYPE type;
//         UINT elem_size;
//         const char *name;
//     }
//     const_tbl[] =
//     {
//         {D3DXPT_FLOAT, sizeof(float) * 4, "SCT_VSFLOAT"},
//         {D3DXPT_BOOL,  sizeof(BOOL),      "SCT_VSBOOL"},
//         {D3DXPT_INT,   sizeof(int) * 4,   "SCT_VSINT"},
//         {D3DXPT_FLOAT, sizeof(float) * 4, "SCT_PSFLOAT"},
//         {D3DXPT_BOOL,  sizeof(BOOL),      "SCT_PSBOOL"},
//         {D3DXPT_INT,   sizeof(int) * 4,   "SCT_PSINT"},
//     };
//
//     BOOL is_heap_buffer = FALSE;
//     unsigned int element_count;
//     void *buffer = value_ptr;
//     D3DXVECTOR4 value;
//     HRESULT ret;
//
//     assert(op < ARRAY_SIZE(const_tbl));
//     element_count = param->bytes / const_tbl[op].elem_size;
//     TRACE("%s, index %u, element_count %u.\n", const_tbl[op].name, index, element_count);
//     if (param->type != const_tbl[op].type)
//     {
//         FIXME("Unexpected param type %u.\n", param->type);
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (param->bytes % const_tbl[op].elem_size || element_count > 1)
//     {
//         unsigned int param_data_size;
//
//         TRACE("Parameter size %u, rows %u, cols %u.\n", param->bytes, param->rows, param->columns);
//
//         if (param->bytes % const_tbl[op].elem_size)
//             ++element_count;
//         if (element_count > 1)
//         {
//             WARN("Setting %u elements.\n", element_count);
//             buffer = calloc(element_count, const_tbl[op].elem_size);
//             if (!buffer)
//             {
//                 ERR("Out of memory.\n");
//                 return E_OUTOFMEMORY;
//             }
//             is_heap_buffer = TRUE;
//         }
//         else
//         {
//             assert(const_tbl[op].elem_size <= sizeof(value));
//             buffer = &value;
//         }
//         param_data_size = min(param->bytes, const_tbl[op].elem_size);
//         memcpy(buffer, value_ptr, param_data_size);
//     }
//
//     switch (op)
//     {
//         case SCT_VSFLOAT:
//             ret = SET_D3D_STATE(effect, SetVertexShaderConstantF, index, (const float *)buffer, element_count);
//             break;
//         case SCT_VSBOOL:
//             ret = SET_D3D_STATE(effect, SetVertexShaderConstantB, index, (const BOOL *)buffer, element_count);
//             break;
//         case SCT_VSINT:
//             ret = SET_D3D_STATE(effect, SetVertexShaderConstantI, index, (const int *)buffer, element_count);
//             break;
//         case SCT_PSFLOAT:
//             ret = SET_D3D_STATE(effect, SetPixelShaderConstantF, index, (const float *)buffer, element_count);
//             break;
//         case SCT_PSBOOL:
//             ret = SET_D3D_STATE(effect, SetPixelShaderConstantB, index, (const BOOL *)buffer, element_count);
//             break;
//         case SCT_PSINT:
//             ret = SET_D3D_STATE(effect, SetPixelShaderConstantI, index, (const int *)buffer, element_count);
//             break;
//         default:
//             ret = D3DERR_INVALIDCALL;
//             break;
//     }
//
//     if (is_heap_buffer)
//         free(buffer);
//
//     return ret;
// }
//
// static HRESULT d3dx9_apply_state(struct d3dx_effect *effect, struct d3dx_pass *pass,
//         struct d3dx_state *state, unsigned int parent_index, BOOL update_all);
//
// static HRESULT d3dx_set_shader_constants(struct d3dx_effect *effect, struct d3dx_pass *pass,
//         struct d3dx_parameter *param, BOOL vs, BOOL update_all)
// {
//     HRESULT hr, ret;
//     struct d3dx_parameter **params;
//     D3DXCONSTANT_DESC *cdesc;
//     unsigned int parameters_count;
//     unsigned int i, j;
//
//     if (!param->param_eval)
//     {
//         FIXME("param_eval structure is null.\n");
//         return D3DERR_INVALIDCALL;
//     }
//     if (FAILED(hr = d3dx_param_eval_set_shader_constants(effect->manager, effect->device,
//             param->param_eval, update_all)))
//         return hr;
//     params = param->param_eval->shader_inputs.inputs_param;
//     cdesc = param->param_eval->shader_inputs.inputs;
//     parameters_count = param->param_eval->shader_inputs.input_count;
//     ret = D3D_OK;
//     for (i = 0; i < parameters_count; ++i)
//     {
//         if (params[i] && params[i]->class == D3DXPC_OBJECT && is_param_type_sampler(params[i]->type))
//         {
//             struct d3dx_sampler *sampler;
//             unsigned int sampler_idx;
//
//             for (sampler_idx = 0; sampler_idx < cdesc[i].RegisterCount; ++sampler_idx)
//             {
//                 sampler = params[i]->element_count ? params[i]->members[sampler_idx].data : params[i]->data;
//                 TRACE("sampler %s, register index %u, state count %u.\n", debugstr_a(params[i]->name),
//                         cdesc[i].RegisterIndex, sampler->state_count);
//                 for (j = 0; j < sampler->state_count; ++j)
//                 {
//                     if (FAILED(hr = d3dx9_apply_state(effect, pass, &sampler->states[j],
//                             cdesc[i].RegisterIndex + sampler_idx + (vs ? D3DVERTEXTEXTURESAMPLER0 : 0),
//                             update_all)))
//                         ret = hr;
//                 }
//             }
//         }
//     }
//     return ret;
// }
//
// static HRESULT d3dx9_apply_state(struct d3dx_effect *effect, struct d3dx_pass *pass,
//         struct d3dx_state *state, unsigned int parent_index, BOOL update_all)
// {
//     struct d3dx_parameter *param;
//     void *param_value;
//     BOOL param_dirty;
//     HRESULT hr;
//
//     TRACE("operation %u, index %u, type %u.\n", state->operation, state->index, state->type);
//
//     if (FAILED(hr = d3dx9_get_param_value_ptr(pass, state, &param_value, &param,
//             update_all, &param_dirty)))
//     {
//         if (!update_all && hr == E_FAIL)
//         {
//             /* Native d3dx9 returns D3D_OK from CommitChanges() involving
//              * out of bounds array access and does not touch the affected
//              * states. */
//             WARN("Returning D3D_OK on out of bounds array access.\n");
//             return D3D_OK;
//         }
//         return hr;
//     }
//
//     if (!(update_all || param_dirty
//             || state_table[state->operation].class == SC_VERTEXSHADER
//             || state_table[state->operation].class == SC_PIXELSHADER
//             || state_table[state->operation].class == SC_SETSAMPLER))
//         return D3D_OK;
//
//     switch (state_table[state->operation].class)
//     {
//         case SC_RENDERSTATE:
//             TRACE("%s, operation %u, value %lu.\n", state_table[state->operation].name,
//                     state_table[state->operation].op, *(DWORD *)param_value);
//             return SET_D3D_STATE(effect, SetRenderState, state_table[state->operation].op, *(DWORD *)param_value);
//         case SC_FVF:
//             TRACE("%s, value %#lx.\n", state_table[state->operation].name, *(DWORD *)param_value);
//             return SET_D3D_STATE(effect, SetFVF, *(DWORD *)param_value);
//         case SC_TEXTURE:
//         {
//             UINT unit;
//
//             unit = parent_index == ~0u ? state->index : parent_index;
//             TRACE("%s, unit %u, value %p.\n", state_table[state->operation].name, unit,
//                     *(IDirect3DBaseTexture9 **)param_value);
//             return SET_D3D_STATE(effect, SetTexture, unit, *(IDirect3DBaseTexture9 **)param_value);
//         }
//         case SC_TEXTURESTAGE:
//             TRACE("%s, stage %u, value %lu.\n", state_table[state->operation].name, state->index, *(DWORD *)param_value);
//             return SET_D3D_STATE(effect, SetTextureStageState, state->index,
//                         state_table[state->operation].op, *(DWORD *)param_value);
//         case SC_SETSAMPLER:
//         {
//             struct d3dx_sampler *sampler;
//             HRESULT ret, hr;
//             unsigned int i;
//
//             sampler = (struct d3dx_sampler *)param_value;
//             TRACE("%s, sampler %u, applying %u states.\n", state_table[state->operation].name, state->index,
//                     sampler->state_count);
//             ret = D3D_OK;
//             for (i = 0; i < sampler->state_count; i++)
//             {
//                 if (FAILED(hr = d3dx9_apply_state(effect, pass, &sampler->states[i], state->index, update_all)))
//                     ret = hr;
//             }
//             return ret;
//         }
//         case SC_SAMPLERSTATE:
//         {
//             UINT sampler;
//
//             sampler = parent_index == ~0u ? state->index : parent_index;
//             TRACE("%s, sampler %u, value %lu.\n", state_table[state->operation].name, sampler, *(DWORD *)param_value);
//             return SET_D3D_STATE(effect, SetSamplerState, sampler, state_table[state->operation].op,
//                     *(DWORD *)param_value);
//         }
//         case SC_VERTEXSHADER:
//             TRACE("%s, shader %p.\n", state_table[state->operation].name, *(IDirect3DVertexShader9 **)param_value);
//             if ((update_all || param_dirty)
//                     && FAILED(hr = SET_D3D_STATE(effect, SetVertexShader,
//                     *(IDirect3DVertexShader9 **)param_value)))
//                 ERR("Could not set vertex shader, hr %#lx.\n", hr);
//             else if (*(IDirect3DVertexShader9 **)param_value)
//                 hr = d3dx_set_shader_constants(effect, pass, param, TRUE, update_all || param_dirty);
//             return hr;
//         case SC_PIXELSHADER:
//             TRACE("%s, shader %p.\n", state_table[state->operation].name, *(IDirect3DPixelShader9 **)param_value);
//             if ((update_all || param_dirty)
//                     && FAILED(hr = SET_D3D_STATE(effect, SetPixelShader,
//                     *(IDirect3DPixelShader9 **)param_value)))
//                 ERR("Could not set pixel shader, hr %#lx.\n", hr);
//             else if (*(IDirect3DPixelShader9 **)param_value)
//                 hr = d3dx_set_shader_constants(effect, pass, param, FALSE, update_all || param_dirty);
//             return hr;
//         case SC_TRANSFORM:
//             TRACE("%s, state %u.\n", state_table[state->operation].name, state->index);
//             return SET_D3D_STATE(effect, SetTransform, state_table[state->operation].op + state->index,
//                     (D3DMATRIX *)param_value);
//         case SC_LIGHTENABLE:
//             TRACE("%s, index %u, value %u.\n", state_table[state->operation].name, state->index, *(BOOL *)param_value);
//             return SET_D3D_STATE(effect, LightEnable, state->index, *(BOOL *)param_value);
//         case SC_LIGHT:
//         {
//             TRACE("%s, index %u, op %u.\n", state_table[state->operation].name, state->index,
//                     state_table[state->operation].op);
//             d3dx9_set_light_parameter(state_table[state->operation].op,
//                     &effect->current_light[state->index], param_value);
//             effect->light_updated |= 1u << state->index;
//             return D3D_OK;
//         }
//         case SC_MATERIAL:
//         {
//             TRACE("%s, index %u, op %u.\n", state_table[state->operation].name, state->index,
//                     state_table[state->operation].op);
//             d3dx9_set_material_parameter(state_table[state->operation].op,
//                     &effect->current_material, param_value);
//             effect->material_updated = TRUE;
//             return D3D_OK;
//         }
//         case SC_NPATCHMODE:
//             TRACE("%s, nsegments %f.\n", state_table[state->operation].name, *(float *)param_value);
//             return SET_D3D_STATE(effect, SetNPatchMode, *(float *)param_value);
//         case SC_SHADERCONST:
//             TRACE("%s, index %u, op %u.\n", state_table[state->operation].name, state->index,
//                 state_table[state->operation].op);
//             return d3dx_set_shader_const_state(effect, state_table[state->operation].op, state->index,
//                 param, param_value);
//         default:
//             FIXME("%s not handled.\n", state_table[state->operation].name);
//             break;
//     }
//     return D3D_OK;
// }
//
// static HRESULT d3dx9_apply_pass_states(struct d3dx_effect *effect, struct d3dx_pass *pass, BOOL update_all)
// {
//     unsigned int i;
//     HRESULT ret;
//     HRESULT hr;
//     ULONG64 new_update_version = next_effect_update_version(effect);
//
//     TRACE("effect %p, pass %p, state_count %u.\n", effect, pass, pass->state_count);
//
//     ret = D3D_OK;
//     for (i = 0; i < pass->state_count; ++i)
//     {
//         if (FAILED(hr = d3dx9_apply_state(effect, pass, &pass->states[i], ~0u, update_all)))
//         {
//             WARN("Error applying state, hr %#lx.\n", hr);
//             ret = hr;
//         }
//     }
//
//     if (effect->light_updated)
//     {
//         for (i = 0; i < ARRAY_SIZE(effect->current_light); ++i)
//         {
//             if ((effect->light_updated & (1u << i))
//                     && FAILED(hr = SET_D3D_STATE(effect, SetLight, i, &effect->current_light[i])))
//             {
//                 WARN("Error setting light, hr %#lx.\n", hr);
//                 ret = hr;
//             }
//         }
//         effect->light_updated = 0;
//     }
//
//     if (effect->material_updated
//             && FAILED(hr = SET_D3D_STATE(effect, SetMaterial, &effect->current_material)))
//     {
//         WARN("Error setting material, hr %#lx.\n", hr);
//         ret = hr;
//     }
//     effect->material_updated = FALSE;
//
//     pass->update_version = new_update_version;
//     return ret;
// }
//
// static void param_set_data_pointer(struct d3dx_parameter *param, unsigned char *data, BOOL child, BOOL free_data)
// {
//     unsigned char *member_data = data;
//     unsigned int i, count;
//
//     count = param->element_count ? param->element_count : param->member_count;
//     for (i = 0; i < count; ++i)
//     {
//         param_set_data_pointer(&param->members[i], member_data, TRUE, free_data);
//         if (data)
//             member_data += param->members[i].bytes;
//     }
//     if (free_data)
//         free_parameter_data(param, child);
//     param->data = data;
// }
//
// static BOOL is_same_parameter(void *param1_, struct d3dx_parameter *param2)
// {
//     struct d3dx_parameter *param1 = (struct d3dx_parameter *)param1_;
//     BOOL matches;
//     unsigned int i, member_count;
//
//     matches = !strcmp(param1->name, param2->name) && param1->class == param2->class
//             && param1->type == param2->type && param1->rows == param2->rows
//             && param1->columns == param2->columns && param1->element_count == param2->element_count
//             && param1->member_count == param2->member_count;
//
//     member_count = param1->element_count ? param1->element_count : param1->member_count;
//
//     if (!matches || !member_count)
//         return matches;
//
//     for (i = 0; i < member_count; ++i)
//     {
//         if (!is_same_parameter(&param1->members[i], &param2->members[i]))
//             return FALSE;
//     }
//     return TRUE;
// }
//
// static HRESULT d3dx_pool_sync_shared_parameter(struct d3dx_effect_pool *pool, struct d3dx_top_level_parameter *param)
// {
//     unsigned int i, free_entry_index;
//     unsigned int new_size, new_count;
//
//     if (!(param->param.flags & PARAMETER_FLAG_SHARED) || !pool || is_param_type_sampler(param->param.type))
//         return D3D_OK;
//
//     free_entry_index = pool->size;
//     for (i = 0; i < pool->size; ++i)
//     {
//         if (!pool->shared_data[i].count)
//             free_entry_index = i;
//         else if (is_same_parameter(&param->param, &pool->shared_data[i].parameters[0]->param))
//             break;
//     }
//     if (i == pool->size)
//     {
//         i = free_entry_index;
//         if (i == pool->size)
//         {
//             struct d3dx_shared_data *new_alloc;
//
//             if (!pool->size)
//             {
//                 new_size = INITIAL_POOL_SIZE;
//                 new_alloc = calloc(new_size, sizeof(*pool->shared_data));
//                 if (!new_alloc)
//                     goto oom;
//             }
//             else
//             {
//                 new_size = pool->size * 2;
//                 new_alloc = _recalloc(pool->shared_data, new_size, sizeof(*pool->shared_data));
//                 if (!new_alloc)
//                     goto oom;
//                 if (new_alloc != pool->shared_data)
//                 {
//                     unsigned int j, k;
//
//                     for (j = 0; j < pool->size; ++j)
//                         for (k = 0; k < new_alloc[j].count; ++k)
//                             new_alloc[j].parameters[k]->shared_data = &new_alloc[j];
//                 }
//             }
//             pool->shared_data = new_alloc;
//             pool->size = new_size;
//         }
//         pool->shared_data[i].data = param->param.data;
//     }
//     else
//     {
//         param_set_data_pointer(&param->param, pool->shared_data[i].data, FALSE, TRUE);
//     }
//     new_count = ++pool->shared_data[i].count;
//     if (new_count >= pool->shared_data[i].size)
//     {
//         struct d3dx_top_level_parameter **new_alloc;
//
//         new_size = pool->shared_data[i].size ? pool->shared_data[i].size * 2 : INITIAL_SHARED_DATA_SIZE;
//         new_alloc = _recalloc(pool->shared_data[i].parameters, new_size, sizeof(*pool->shared_data[i].parameters));
//         if (!new_alloc)
//             goto oom;
//         pool->shared_data[i].parameters = new_alloc;
//         pool->shared_data[i].size = new_size;
//     }
//
//     param->shared_data = &pool->shared_data[i];
//     pool->shared_data[i].parameters[new_count - 1] = param;
//
//     TRACE("name %s, parameter idx %u, new refcount %u.\n", debugstr_a(param->param.name), i,
//             new_count);
//
//     return D3D_OK;
//
// oom:
//     ERR("Out of memory.\n");
//     return E_OUTOFMEMORY;
// }
//
// static BOOL param_zero_data_func(void *dummy, struct d3dx_parameter *param)
// {
//     param->data = NULL;
//     return FALSE;
// }
//
// static void d3dx_pool_release_shared_parameter(struct d3dx_top_level_parameter *param)
// {
//     unsigned int new_count;
//
//     if (!(param->param.flags & PARAMETER_FLAG_SHARED) || !param->shared_data)
//         return;
//     new_count = --param->shared_data->count;
//
//     TRACE("param %p, param->shared_data %p, new_count %d.\n", param, param->shared_data, new_count);
//
//     if (new_count)
//     {
//         unsigned int i;
//
//         for (i = 0; i < new_count; ++i)
//         {
//             if (param->shared_data->parameters[i] == param)
//             {
//                 memmove(&param->shared_data->parameters[i],
//                         &param->shared_data->parameters[i + 1],
//                         sizeof(param->shared_data->parameters[i]) * (new_count - i));
//                 break;
//             }
//         }
//         walk_parameter_tree(&param->param, param_zero_data_func, NULL);
//     }
//     else
//     {
//         free(param->shared_data->parameters);
//         param->shared_data->parameters = NULL;
//         /* Zeroing table size is required as the entry in pool parameters table can be reused. */
//         param->shared_data->size = 0;
//         param->shared_data = NULL;
//     }
// }
//
// static inline struct d3dx_effect_pool *impl_from_ID3DXEffectPool(ID3DXEffectPool *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3dx_effect_pool, ID3DXEffectPool_iface);
// }
//
// static inline struct d3dx_effect_pool *unsafe_impl_from_ID3DXEffectPool(ID3DXEffectPool *iface);
//
// static inline struct d3dx_effect *impl_from_ID3DXEffect(ID3DXEffect *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3dx_effect, ID3DXEffect_iface);
// }
//
// /*** IUnknown methods ***/
// static HRESULT WINAPI d3dx_effect_QueryInterface(ID3DXEffect *iface, REFIID riid, void **object)
// {
//     TRACE("(%p)->(%s, %p)\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_IUnknown) ||
//         IsEqualGUID(riid, &IID_ID3DXEffect))
//     {
//         iface->lpVtbl->AddRef(iface);
//         *object = iface;
//         return S_OK;
//     }
//
//     ERR("Interface %s not found\n", debugstr_guid(riid));
//
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI d3dx_effect_AddRef(ID3DXEffect *iface)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     ULONG refcount = InterlockedIncrement(&effect->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", effect, refcount);
//
//     return refcount;
// }
//
// static ULONG WINAPI d3dx_effect_Release(ID3DXEffect *iface)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     ULONG refcount = InterlockedDecrement(&effect->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", effect, refcount);
//
//     if (!refcount)
//         d3dx_effect_cleanup(effect);
//
//     return refcount;
// }
//
// /*** ID3DXBaseEffect methods ***/
// static HRESULT WINAPI d3dx_effect_GetDesc(ID3DXEffect *iface, D3DXEFFECT_DESC *desc)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//
//     TRACE("iface %p, desc %p.\n", iface, desc);
//
//     if (!desc)
//     {
//         WARN("Invalid argument specified.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     desc->Creator = "D3DX Effect Compiler";
//     desc->Functions = 0;
//     desc->Parameters = effect->params.count;
//     desc->Techniques = effect->technique_count;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx_effect_GetParameterDesc(ID3DXEffect *iface, D3DXHANDLE parameter,
//         D3DXPARAMETER_DESC *desc)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, desc %p.\n", iface, parameter, desc);
//
//     if (!desc || !param)
//     {
//         WARN("Invalid argument specified.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     desc->Name = param->name;
//     desc->Semantic = param->semantic;
//     desc->Class = param->class;
//     desc->Type = param->type;
//     desc->Rows = param->rows;
//     desc->Columns = param->columns;
//     desc->Elements = param->element_count;
//     desc->Annotations = is_top_level_parameter(param)
//             ? top_level_parameter_from_parameter(param)->annotation_count : 0;
//     desc->StructMembers = param->member_count;
//     desc->Flags = param->flags;
//     desc->Bytes = param->bytes;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx_effect_GetTechniqueDesc(ID3DXEffect *iface, D3DXHANDLE technique,
//         D3DXTECHNIQUE_DESC *desc)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_technique *tech = technique ? get_valid_technique(effect, technique) : &effect->techniques[0];
//
//     TRACE("iface %p, technique %p, desc %p.\n", iface, technique, desc);
//
//     if (!desc || !tech)
//     {
//         WARN("Invalid argument specified.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     desc->Name = tech->name;
//     desc->Passes = tech->pass_count;
//     desc->Annotations = tech->annotation_count;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx_effect_GetPassDesc(ID3DXEffect *iface, D3DXHANDLE pass_handle, D3DXPASS_DESC *desc)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_pass *pass = get_valid_pass(effect, pass_handle);
//     unsigned int i;
//
//     TRACE("iface %p, pass %p, desc %p.\n", iface, pass, desc);
//
//     if (!desc || !pass)
//     {
//         WARN("Invalid argument specified.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     desc->Name = pass->name;
//     desc->Annotations = pass->annotation_count;
//
//     desc->pVertexShaderFunction = NULL;
//     desc->pPixelShaderFunction = NULL;
//
//     if (effect->flags & D3DXFX_NOT_CLONEABLE)
//         return D3D_OK;
//
//     for (i = 0; i < pass->state_count; ++i)
//     {
//         struct d3dx_state *state = &pass->states[i];
//
//         if (state_table[state->operation].class == SC_VERTEXSHADER
//                 || state_table[state->operation].class == SC_PIXELSHADER)
//         {
//             struct d3dx_parameter *param;
//             void *param_value;
//             BOOL param_dirty;
//             HRESULT hr;
//             void *data;
//
//             if (FAILED(hr = d3dx9_get_param_value_ptr(pass, &pass->states[i], &param_value, &param,
//                     FALSE, &param_dirty)))
//                 return hr;
//
//             data = param->object_id ? effect->objects[param->object_id].data : NULL;
//             if (state_table[state->operation].class == SC_VERTEXSHADER)
//                 desc->pVertexShaderFunction = data;
//             else
//                 desc->pPixelShaderFunction = data;
//         }
//     }
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx_effect_GetFunctionDesc(ID3DXEffect *iface, D3DXHANDLE shader,
//         D3DXFUNCTION_DESC *desc)
// {
//     FIXME("iface %p, shader %p, desc %p stub.\n", iface, shader, desc);
//
//     return E_NOTIMPL;
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_GetParameter(ID3DXEffect *iface, D3DXHANDLE parameter, UINT index)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, index %u.\n", iface, parameter, index);
//
//     if (!parameter)
//     {
//         if (index < effect->params.count)
//         {
//             TRACE("Returning parameter %p.\n", &effect->params.parameters[index]);
//             return get_parameter_handle(&effect->params.parameters[index].param);
//         }
//     }
//     else
//     {
//         if (param && !param->element_count && index < param->member_count)
//         {
//             TRACE("Returning parameter %p.\n", &param->members[index]);
//             return get_parameter_handle(&param->members[index]);
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_GetParameterByName(ID3DXEffect *iface, D3DXHANDLE parameter,
//         const char *name)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//     D3DXHANDLE handle;
//
//     TRACE("iface %p, parameter %p, name %s.\n", iface, parameter, debugstr_a(name));
//
//     if (!name)
//     {
//         handle = get_parameter_handle(param);
//         TRACE("Returning parameter %p.\n", handle);
//         return handle;
//     }
//
//     handle = get_parameter_handle(get_parameter_by_name(&effect->params, param, name));
//     TRACE("Returning parameter %p.\n", handle);
//
//     return handle;
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_GetParameterBySemantic(ID3DXEffect *iface, D3DXHANDLE parameter,
//         const char *semantic)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//     struct d3dx_parameter *temp_param;
//     unsigned int i;
//
//     TRACE("iface %p, parameter %p, semantic %s.\n", iface, parameter, debugstr_a(semantic));
//
//     if (!parameter)
//     {
//         for (i = 0; i < effect->params.count; ++i)
//         {
//             temp_param = &effect->params.parameters[i].param;
//
//             if (!temp_param->semantic)
//             {
//                 if (!semantic)
//                 {
//                     TRACE("Returning parameter %p\n", temp_param);
//                     return get_parameter_handle(temp_param);
//                 }
//                 continue;
//             }
//
//             if (!stricmp(temp_param->semantic, semantic))
//             {
//                 TRACE("Returning parameter %p\n", temp_param);
//                 return get_parameter_handle(temp_param);
//             }
//         }
//     }
//     else if (param)
//     {
//         for (i = 0; i < param->member_count; ++i)
//         {
//             temp_param = &param->members[i];
//
//             if (!temp_param->semantic)
//             {
//                 if (!semantic)
//                 {
//                     TRACE("Returning parameter %p\n", temp_param);
//                     return get_parameter_handle(temp_param);
//                 }
//                 continue;
//             }
//
//             if (!stricmp(temp_param->semantic, semantic))
//             {
//                 TRACE("Returning parameter %p\n", temp_param);
//                 return get_parameter_handle(temp_param);
//             }
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_GetParameterElement(ID3DXEffect *iface, D3DXHANDLE parameter, UINT index)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, index %u.\n", iface, parameter, index);
//
//     if (!param)
//     {
//         if (index < effect->params.count)
//         {
//             TRACE("Returning parameter %p.\n", &effect->params.parameters[index]);
//             return get_parameter_handle(&effect->params.parameters[index].param);
//         }
//     }
//     else
//     {
//         if (index < param->element_count)
//         {
//             TRACE("Returning parameter %p.\n", &param->members[index]);
//             return get_parameter_handle(&param->members[index]);
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_GetTechnique(ID3DXEffect *iface, UINT index)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//
//     TRACE("iface %p, index %u.\n", iface, index);
//
//     if (index >= effect->technique_count)
//     {
//         WARN("Invalid argument specified.\n");
//         return NULL;
//     }
//
//     TRACE("Returning technique %p.\n", &effect->techniques[index]);
//
//     return get_technique_handle(&effect->techniques[index]);
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_GetTechniqueByName(ID3DXEffect *iface, const char *name)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_technique *tech = get_technique_by_name(effect, name);
//
//     TRACE("iface %p, name %s.\n", iface, debugstr_a(name));
//
//     if (tech)
//     {
//         D3DXHANDLE t = get_technique_handle(tech);
//         TRACE("Returning technique %p\n", t);
//         return t;
//     }
//
//     WARN("Technique not found.\n");
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_GetPass(ID3DXEffect *iface, D3DXHANDLE technique, UINT index)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_technique *tech = get_valid_technique(effect, technique);
//
//     TRACE("iface %p, technique %p, index %u.\n", iface, technique, index);
//
//     if (tech && index < tech->pass_count)
//     {
//         TRACE("Returning pass %p\n", &tech->passes[index]);
//         return get_pass_handle(&tech->passes[index]);
//     }
//
//     WARN("Pass not found.\n");
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_GetPassByName(ID3DXEffect *iface, D3DXHANDLE technique, const char *name)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_technique *tech = get_valid_technique(effect, technique);
//
//     TRACE("iface %p, technique %p, name %s.\n", iface, technique, debugstr_a(name));
//
//     if (tech && name)
//     {
//         unsigned int i;
//
//         for (i = 0; i < tech->pass_count; ++i)
//         {
//             struct d3dx_pass *pass = &tech->passes[i];
//
//             if (!strcmp(pass->name, name))
//             {
//                 TRACE("Returning pass %p\n", pass);
//                 return get_pass_handle(pass);
//             }
//         }
//     }
//
//     WARN("Pass not found.\n");
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_GetFunction(ID3DXEffect *iface, UINT index)
// {
//     FIXME("iface %p, index %u stub.\n", iface, index);
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_GetFunctionByName(ID3DXEffect *iface, const char *name)
// {
//     FIXME("iface %p, name %s stub.\n", iface, debugstr_a(name));
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_GetAnnotation(ID3DXEffect *iface, D3DXHANDLE object, UINT index)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *annotations = NULL;
//     unsigned int annotation_count;
//
//     TRACE("iface %p, object %p, index %u.\n", iface, object, index);
//
//     annotation_count = get_annotation_from_object(effect, object, &annotations);
//
//     if (index < annotation_count)
//     {
//         TRACE("Returning parameter %p\n", &annotations[index]);
//         return get_parameter_handle(&annotations[index]);
//     }
//
//     WARN("Annotation not found.\n");
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_GetAnnotationByName(ID3DXEffect *iface, D3DXHANDLE object,
//         const char *name)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *annotation = NULL;
//     struct d3dx_parameter *annotations = NULL;
//     unsigned int annotation_count;
//
//     TRACE("iface %p, object %p, name %s.\n", iface, object, debugstr_a(name));
//
//     if (!name)
//     {
//         WARN("Invalid argument specified\n");
//         return NULL;
//     }
//
//     annotation_count = get_annotation_from_object(effect, object, &annotations);
//
//     annotation = get_annotation_by_name(effect, annotation_count, annotations, name);
//     if (annotation)
//     {
//         TRACE("Returning parameter %p\n", annotation);
//         return get_parameter_handle(annotation);
//     }
//
//     WARN("Annotation not found.\n");
//
//     return NULL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetValue(ID3DXEffect *iface, D3DXHANDLE parameter,
//         const void *data, UINT bytes)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, data %p, bytes %u.\n", iface, parameter, data, bytes);
//
//     if (!param)
//     {
//         WARN("Invalid parameter %p specified.\n", parameter);
//         return D3DERR_INVALIDCALL;
//     }
//     if (param->class == D3DXPC_OBJECT && is_param_type_sampler(param->type))
//     {
//         WARN("Parameter is a sampler, returning E_FAIL.\n");
//         return E_FAIL;
//     }
//
//     if (data && param->bytes <= bytes)
//         return set_value(param, data, bytes, param_get_data_and_dirtify(effect, param, param->bytes, TRUE));
//
//     WARN("Invalid argument specified.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetValue(ID3DXEffect *iface, D3DXHANDLE parameter, void *data, UINT bytes)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//     unsigned int i;
//
//     TRACE("iface %p, parameter %p, data %p, bytes %u.\n", iface, parameter, data, bytes);
//
//     if (!param)
//     {
//         WARN("Invalid parameter %p specified.\n", parameter);
//         return D3DERR_INVALIDCALL;
//     }
//     if (param->class == D3DXPC_OBJECT && is_param_type_sampler(param->type))
//     {
//         WARN("Parameter is a sampler, returning E_FAIL.\n");
//         return E_FAIL;
//     }
//
//     if (data && param->bytes <= bytes)
//     {
//         TRACE("Type %s.\n", debug_d3dxparameter_type(param->type));
//
//         switch (param->type)
//         {
//             case D3DXPT_VOID:
//             case D3DXPT_INT:
//             case D3DXPT_FLOAT:
//             case D3DXPT_STRING:
//                 break;
//
//             case D3DXPT_BOOL:
//             {
//                 BOOL *src = (BOOL *)param->data;
//                 BOOL *dst = (BOOL *)data;
//
//                 for (i = 0; i < (param->bytes / sizeof(*src)); ++i)
//                     dst[i] = !!src[i];
//
//                 return D3D_OK;
//             }
//
//             case D3DXPT_VERTEXSHADER:
//             case D3DXPT_PIXELSHADER:
//             case D3DXPT_TEXTURE:
//             case D3DXPT_TEXTURE1D:
//             case D3DXPT_TEXTURE2D:
//             case D3DXPT_TEXTURE3D:
//             case D3DXPT_TEXTURECUBE:
//                 for (i = 0; i < (param->element_count ? param->element_count : 1); ++i)
//                 {
//                     IUnknown *unk = ((IUnknown **)param->data)[i];
//                     if (unk)
//                         IUnknown_AddRef(unk);
//                 }
//                 break;
//
//             default:
//                 FIXME("Unhandled type %s.\n", debug_d3dxparameter_type(param->type));
//                 break;
//         }
//
//         TRACE("Copy %u bytes.\n", param->bytes);
//         memcpy(data, param->data, param->bytes);
//         return D3D_OK;
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetBool(ID3DXEffect *iface, D3DXHANDLE parameter, BOOL b)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, b %#x.\n", iface, parameter, b);
//
//     if (param && !param->element_count && param->rows == 1 && param->columns == 1)
//     {
//         set_number(param_get_data_and_dirtify(effect, param, sizeof(int), TRUE),
//                 param->type, &b, D3DXPT_BOOL);
//         return D3D_OK;
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetBool(ID3DXEffect *iface, D3DXHANDLE parameter, BOOL *b)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, b %p.\n", iface, parameter, b);
//
//     if (b && param && !param->element_count && param->rows == 1 && param->columns == 1)
//     {
//         set_number(b, D3DXPT_BOOL, param->data, param->type);
//         TRACE("Returning %s\n", *b ? "TRUE" : "FALSE");
//         return D3D_OK;
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetBoolArray(ID3DXEffect *iface, D3DXHANDLE parameter, const BOOL *b, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//     DWORD *data;
//
//     TRACE("iface %p, parameter %p, b %p, count %u.\n", iface, parameter, b, count);
//
//     if (param)
//     {
//         unsigned int i, size = min(count, param->bytes / sizeof(DWORD));
//
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_MATRIX_ROWS:
//                 data = param_get_data_and_dirtify(effect, param, size * sizeof(int), TRUE);
//                 for (i = 0; i < size; ++i)
//                 {
//                     /* don't crop the input, use D3DXPT_INT instead of D3DXPT_BOOL */
//                     set_number(data + i, param->type, &b[i], D3DXPT_INT);
//                 }
//                 return D3D_OK;
//
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetBoolArray(ID3DXEffect *iface, D3DXHANDLE parameter, BOOL *b, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, b %p, count %u.\n", iface, parameter, b, count);
//
//     if (b && param && (param->class == D3DXPC_SCALAR
//             || param->class == D3DXPC_VECTOR
//             || param->class == D3DXPC_MATRIX_ROWS
//             || param->class == D3DXPC_MATRIX_COLUMNS))
//     {
//         unsigned int i, size = min(count, param->bytes / sizeof(DWORD));
//
//         for (i = 0; i < size; ++i)
//         {
//             set_number(&b[i], D3DXPT_BOOL, (DWORD *)param->data + i, param->type);
//         }
//         return D3D_OK;
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetInt(ID3DXEffect *iface, D3DXHANDLE parameter, INT n)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, n %d.\n", iface, parameter, n);
//
//     if (param && !param->element_count)
//     {
//         if (param->rows == 1 && param->columns == 1)
//         {
//             DWORD value;
//
//             set_number(&value, param->type, &n, D3DXPT_INT);
//             *(DWORD *)param_get_data_and_dirtify(effect, param, sizeof(int),
//                     value != *(DWORD *)param->data) = value;
//             return D3D_OK;
//         }
//
//         /* Split the value if parameter is a vector with dimension 3 or 4. */
//         if (param->type == D3DXPT_FLOAT
//                 && ((param->class == D3DXPC_VECTOR && param->columns != 2)
//                 || (param->class == D3DXPC_MATRIX_ROWS && param->rows != 2 && param->columns == 1)))
//         {
//             float *data;
//
//             TRACE("Vector fixup.\n");
//
//             data = param_get_data_and_dirtify(effect, param,
//                     min(4, param->rows * param->columns) * sizeof(float), TRUE);
//
//             data[0] = ((n & 0xff0000) >> 16) * INT_FLOAT_MULTI_INVERSE;
//             data[1] = ((n & 0xff00) >> 8) * INT_FLOAT_MULTI_INVERSE;
//             data[2] = (n & 0xff) * INT_FLOAT_MULTI_INVERSE;
//             if (param->rows * param->columns > 3)
//                 data[3] = ((n & 0xff000000) >> 24) * INT_FLOAT_MULTI_INVERSE;
//
//             return D3D_OK;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetInt(ID3DXEffect *iface, D3DXHANDLE parameter, INT *n)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, n %p.\n", iface, parameter, n);
//
//     if (n && param && !param->element_count)
//     {
//         if (param->columns == 1 && param->rows == 1)
//         {
//             set_number(n, D3DXPT_INT, param->data, param->type);
//             TRACE("Returning %d.\n", *n);
//             return D3D_OK;
//         }
//
//         if (param->type == D3DXPT_FLOAT &&
//                 ((param->class == D3DXPC_VECTOR && param->columns != 2)
//                 || (param->class == D3DXPC_MATRIX_ROWS && param->rows != 2 && param->columns == 1)))
//         {
//             TRACE("Vector fixup.\n");
//
//             *n = min(max(0.0f, *((float *)param->data + 2)), 1.0f) * INT_FLOAT_MULTI;
//             *n += ((int)(min(max(0.0f, *((float *)param->data + 1)), 1.0f) * INT_FLOAT_MULTI)) << 8;
//             *n += ((int)(min(max(0.0f, *((float *)param->data + 0)), 1.0f) * INT_FLOAT_MULTI)) << 16;
//             if (param->columns * param->rows > 3)
//                 *n += ((int)(min(max(0.0f, *((float *)param->data + 3)), 1.0f) * INT_FLOAT_MULTI)) << 24;
//
//             TRACE("Returning %d.\n", *n);
//             return D3D_OK;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetIntArray(ID3DXEffect *iface, D3DXHANDLE parameter, const INT *n, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//     DWORD *data;
//
//     TRACE("iface %p, parameter %p, n %p, count %u.\n", iface, parameter, n, count);
//
//     if (param)
//     {
//         unsigned int i, size = min(count, param->bytes / sizeof(DWORD));
//
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_MATRIX_ROWS:
//                 data = param_get_data_and_dirtify(effect, param, size * sizeof(int), TRUE);
//                 for (i = 0; i < size; ++i)
//                     set_number(data + i, param->type, &n[i], D3DXPT_INT);
//                 return D3D_OK;
//
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetIntArray(ID3DXEffect *iface, D3DXHANDLE parameter, INT *n, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, n %p, count %u.\n", iface, parameter, n, count);
//
//     if (n && param && (param->class == D3DXPC_SCALAR
//             || param->class == D3DXPC_VECTOR
//             || param->class == D3DXPC_MATRIX_ROWS
//             || param->class == D3DXPC_MATRIX_COLUMNS))
//     {
//         unsigned int i, size = min(count, param->bytes / sizeof(DWORD));
//
//         for (i = 0; i < size; ++i)
//             set_number(&n[i], D3DXPT_INT, (DWORD *)param->data + i, param->type);
//         return D3D_OK;
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetFloat(ID3DXEffect *iface, D3DXHANDLE parameter, float f)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, f %.8e.\n", iface, parameter, f);
//
//     if (param && !param->element_count && param->rows == 1 && param->columns == 1)
//     {
//         DWORD value;
//
//         set_number(&value, param->type, &f, D3DXPT_FLOAT);
//         *(DWORD *)param_get_data_and_dirtify(effect, param, sizeof(float),
//                 value != *(DWORD *)param->data) = value;
//         return D3D_OK;
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetFloat(ID3DXEffect *iface, D3DXHANDLE parameter, float *f)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, f %p.\n", iface, parameter, f);
//
//     if (f && param && !param->element_count && param->columns == 1 && param->rows == 1)
//     {
//         set_number(f, D3DXPT_FLOAT, (DWORD *)param->data, param->type);
//         TRACE("Returning %f.\n", *f);
//         return D3D_OK;
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetFloatArray(ID3DXEffect *iface, D3DXHANDLE parameter,
//         const float *f, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//     DWORD *data;
//
//     TRACE("iface %p, parameter %p, f %p, count %u.\n", iface, parameter, f, count);
//
//     if (param)
//     {
//         unsigned int i, size = min(count, param->bytes / sizeof(DWORD));
//
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_MATRIX_ROWS:
//                 data = param_get_data_and_dirtify(effect, param, size * sizeof(float), TRUE);
//                 for (i = 0; i < size; ++i)
//                     set_number(data + i, param->type, &f[i], D3DXPT_FLOAT);
//                 return D3D_OK;
//
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetFloatArray(ID3DXEffect *iface, D3DXHANDLE parameter, float *f, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, f %p, count %u.\n", iface, parameter, f, count);
//
//     if (f && param && (param->class == D3DXPC_SCALAR
//             || param->class == D3DXPC_VECTOR
//             || param->class == D3DXPC_MATRIX_ROWS
//             || param->class == D3DXPC_MATRIX_COLUMNS))
//     {
//         unsigned int i, size = min(count, param->bytes / sizeof(DWORD));
//
//         for (i = 0; i < size; ++i)
//             set_number(&f[i], D3DXPT_FLOAT, (DWORD *)param->data + i, param->type);
//         return D3D_OK;
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetVector(ID3DXEffect *iface, D3DXHANDLE parameter, const D3DXVECTOR4 *vector)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, vector %p.\n", iface, parameter, vector);
//
//     if (param && !param->element_count)
//     {
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//                 if (param->type == D3DXPT_INT && param->bytes == 4)
//                 {
//                     DWORD tmp;
//
//                     TRACE("INT fixup.\n");
//                     tmp = max(min(vector->z, 1.0f), 0.0f) * INT_FLOAT_MULTI;
//                     tmp += ((DWORD)(max(min(vector->y, 1.0f), 0.0f) * INT_FLOAT_MULTI)) << 8;
//                     tmp += ((DWORD)(max(min(vector->x, 1.0f), 0.0f) * INT_FLOAT_MULTI)) << 16;
//                     tmp += ((DWORD)(max(min(vector->w, 1.0f), 0.0f) * INT_FLOAT_MULTI)) << 24;
//
//                     *(int *)param_get_data_and_dirtify(effect, param, sizeof(int), TRUE) = tmp;
//                     return D3D_OK;
//                 }
//                 if (param->type == D3DXPT_FLOAT)
//                 {
//                     memcpy(param_get_data_and_dirtify(effect, param, param->columns * sizeof(float), TRUE),
//                             vector, param->columns * sizeof(float));
//                     return D3D_OK;
//                 }
//
//                 set_vector(param, vector, param_get_data_and_dirtify(effect, param, param->columns * sizeof(float), TRUE));
//                 return D3D_OK;
//
//             case D3DXPC_MATRIX_ROWS:
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetVector(ID3DXEffect *iface, D3DXHANDLE parameter, D3DXVECTOR4 *vector)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, vector %p.\n", iface, parameter, vector);
//
//     if (vector && param && !param->element_count)
//     {
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//                 if (param->type == D3DXPT_INT && param->bytes == 4)
//                 {
//                     TRACE("INT fixup.\n");
//                     vector->x = (((*(int *)param->data) & 0xff0000) >> 16) * INT_FLOAT_MULTI_INVERSE;
//                     vector->y = (((*(int *)param->data) & 0xff00) >> 8) * INT_FLOAT_MULTI_INVERSE;
//                     vector->z = ((*(int *)param->data) & 0xff) * INT_FLOAT_MULTI_INVERSE;
//                     vector->w = (((*(int *)param->data) & 0xff000000) >> 24) * INT_FLOAT_MULTI_INVERSE;
//                     return D3D_OK;
//                 }
//                 get_vector(param, vector);
//                 return D3D_OK;
//
//             case D3DXPC_MATRIX_ROWS:
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetVectorArray(ID3DXEffect *iface, D3DXHANDLE parameter,
//         const D3DXVECTOR4 *vector, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, vector %p, count %u.\n", iface, parameter, vector, count);
//
//     if (param && param->element_count && param->element_count >= count)
//     {
//         unsigned int i;
//         BYTE *data;
//
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_VECTOR:
//                 data = param_get_data_and_dirtify(effect, param, count * param->columns * sizeof(float), TRUE);
//
//                 if (param->type == D3DXPT_FLOAT)
//                 {
//                     if (param->columns == 4)
//                     {
//                         memcpy(data, vector, count * 4 * sizeof(float));
//                     }
//                     else
//                     {
//                         for (i = 0; i < count; ++i)
//                             memcpy((float *)data + param->columns * i, vector + i,
//                                     param->columns * sizeof(float));
//                     }
//                     return D3D_OK;
//                 }
//
//                 for (i = 0; i < count; ++i)
//                     set_vector(&param->members[i], &vector[i], data + i * param->columns * sizeof(float));
//
//                 return D3D_OK;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_MATRIX_ROWS:
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetVectorArray(ID3DXEffect *iface, D3DXHANDLE parameter,
//         D3DXVECTOR4 *vector, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, vector %p, count %u.\n", iface, parameter, vector, count);
//
//     if (!count)
//         return D3D_OK;
//
//     if (vector && param && count <= param->element_count)
//     {
//         unsigned int i;
//
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_VECTOR:
//                 for (i = 0; i < count; ++i)
//                     get_vector(&param->members[i], &vector[i]);
//                 return D3D_OK;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_MATRIX_ROWS:
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetMatrix(ID3DXEffect *iface, D3DXHANDLE parameter, const D3DXMATRIX *matrix)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, matrix %p.\n", iface, parameter, matrix);
//
//     if (param && !param->element_count)
//     {
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_MATRIX_ROWS:
//                 set_matrix(param, matrix, param_get_data_and_dirtify(effect, param,
//                         param->rows * param->columns * sizeof(float), TRUE));
//                 return D3D_OK;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetMatrix(ID3DXEffect *iface, D3DXHANDLE parameter, D3DXMATRIX *matrix)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, matrix %p.\n", iface, parameter, matrix);
//
//     if (matrix && param && !param->element_count)
//     {
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_MATRIX_ROWS:
//                 get_matrix(param, matrix, FALSE);
//                 return D3D_OK;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetMatrixArray(ID3DXEffect *iface, D3DXHANDLE parameter,
//         const D3DXMATRIX *matrix, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, matrix %p, count %u.\n", iface, parameter, matrix, count);
//
//     if (param && param->element_count >= count)
//     {
//         unsigned int i;
//         BYTE *data;
//
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_MATRIX_ROWS:
//                 data = param_get_data_and_dirtify(effect, param, count * param->rows
//                         * param->columns * sizeof(float), TRUE);
//
//                 for (i = 0; i < count; ++i)
//                     set_matrix(&param->members[i], &matrix[i],
//                             data + i * param->rows * param->columns * sizeof(float));
//
//                 return D3D_OK;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetMatrixArray(ID3DXEffect *iface, D3DXHANDLE parameter,
//         D3DXMATRIX *matrix, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, matrix %p, count %u.\n", iface, parameter, matrix, count);
//
//     if (!count)
//         return D3D_OK;
//
//     if (matrix && param && count <= param->element_count)
//     {
//         unsigned int i;
//
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_MATRIX_ROWS:
//                 for (i = 0; i < count; ++i)
//                     get_matrix(&param->members[i], &matrix[i], FALSE);
//                 return D3D_OK;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetMatrixPointerArray(ID3DXEffect *iface, D3DXHANDLE parameter,
//         const D3DXMATRIX **matrix, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, matrix %p, count %u.\n", iface, parameter, matrix, count);
//
//     if (param && count <= param->element_count)
//     {
//         unsigned int i;
//         BYTE *data;
//
//         switch (param->class)
//         {
//             case D3DXPC_MATRIX_ROWS:
//                 data = param_get_data_and_dirtify(effect, param, count * param->rows
//                         * param->columns * sizeof(float), TRUE);
//
//                 for (i = 0; i < count; ++i)
//                     set_matrix(&param->members[i], matrix[i], data + i * param->rows
//                             * param->columns * sizeof(float));
//
//                 return D3D_OK;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_OBJECT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetMatrixPointerArray(ID3DXEffect *iface, D3DXHANDLE parameter,
//         D3DXMATRIX **matrix, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, matrix %p, count %u.\n", iface, parameter, matrix, count);
//
//     if (!count)
//         return D3D_OK;
//
//     if (param && matrix && count <= param->element_count)
//     {
//         unsigned int i;
//
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_MATRIX_ROWS:
//                 for (i = 0; i < count; ++i)
//                     get_matrix(&param->members[i], matrix[i], FALSE);
//                 return D3D_OK;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_OBJECT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetMatrixTranspose(ID3DXEffect *iface, D3DXHANDLE parameter,
//         const D3DXMATRIX *matrix)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, matrix %p.\n", iface, parameter, matrix);
//
//     if (param && !param->element_count)
//     {
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_MATRIX_ROWS:
//                 set_matrix_transpose(param, matrix, param_get_data_and_dirtify(effect, param,
//                         param->rows * param->columns * sizeof(float), TRUE));
//                 return D3D_OK;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetMatrixTranspose(ID3DXEffect *iface, D3DXHANDLE parameter,
//         D3DXMATRIX *matrix)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, matrix %p.\n", iface, parameter, matrix);
//
//     if (matrix && param && !param->element_count)
//     {
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//                 get_matrix(param, matrix, FALSE);
//                 return D3D_OK;
//
//             case D3DXPC_MATRIX_ROWS:
//                 get_matrix(param, matrix, TRUE);
//                 return D3D_OK;
//
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetMatrixTransposeArray(ID3DXEffect *iface, D3DXHANDLE parameter,
//         const D3DXMATRIX *matrix, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, matrix %p, count %u.\n", iface, parameter, matrix, count);
//
//     if (param && param->element_count >= count)
//     {
//         unsigned int i;
//         BYTE *data;
//
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_MATRIX_ROWS:
//                 data = param_get_data_and_dirtify(effect, param, count * param->rows
//                         * param->columns * sizeof(float), TRUE);
//
//                 for (i = 0; i < count; ++i)
//                     set_matrix_transpose(&param->members[i], &matrix[i], data
//                             + i * param->rows * param->columns * sizeof(float));
//
//                 return D3D_OK;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetMatrixTransposeArray(ID3DXEffect *iface, D3DXHANDLE parameter,
//         D3DXMATRIX *matrix, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, matrix %p, count %u.\n", iface, parameter, matrix, count);
//
//     if (!count)
//         return D3D_OK;
//
//     if (matrix && param && count <= param->element_count)
//     {
//         unsigned int i;
//
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_MATRIX_ROWS:
//                 for (i = 0; i < count; ++i)
//                     get_matrix(&param->members[i], &matrix[i], TRUE);
//                 return D3D_OK;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_OBJECT:
//             case D3DXPC_STRUCT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetMatrixTransposePointerArray(ID3DXEffect *iface, D3DXHANDLE parameter,
//         const D3DXMATRIX **matrix, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, matrix %p, count %u.\n", iface, parameter, matrix, count);
//
//     if (param && count <= param->element_count)
//     {
//         unsigned int i;
//         BYTE *data;
//
//         switch (param->class)
//         {
//             case D3DXPC_MATRIX_ROWS:
//                 data = param_get_data_and_dirtify(effect, param, count * param->rows
//                         * param->columns * sizeof(float), TRUE);
//
//                 for (i = 0; i < count; ++i)
//                     set_matrix_transpose(&param->members[i], matrix[i], data
//                             + i * param->rows * param->columns * sizeof(float));
//
//                 return D3D_OK;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_OBJECT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetMatrixTransposePointerArray(ID3DXEffect *iface, D3DXHANDLE parameter,
//         D3DXMATRIX **matrix, UINT count)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, matrix %p, count %u.\n", iface, parameter, matrix, count);
//
//     if (!count)
//         return D3D_OK;
//
//     if (matrix && param && count <= param->element_count)
//     {
//         unsigned int i;
//
//         TRACE("Class %s.\n", debug_d3dxparameter_class(param->class));
//
//         switch (param->class)
//         {
//             case D3DXPC_MATRIX_ROWS:
//                 for (i = 0; i < count; ++i)
//                     get_matrix(&param->members[i], matrix[i], TRUE);
//                 return D3D_OK;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_OBJECT:
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetString(ID3DXEffect *iface, D3DXHANDLE parameter, const char *string)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, string %s.\n", iface, parameter, debugstr_a(string));
//
//     if (param && param->type == D3DXPT_STRING)
//         return set_string(param_get_data_and_dirtify(effect, param, sizeof(void *), TRUE), string);
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetString(ID3DXEffect *iface, D3DXHANDLE parameter, const char **string)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, string %p.\n", iface, parameter, string);
//
//     if (string && param && !param->element_count && param->type == D3DXPT_STRING)
//     {
//         *string = *(const char **)param->data;
//         TRACE("Returning %s.\n", debugstr_a(*string));
//         return D3D_OK;
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetTexture(ID3DXEffect *iface, D3DXHANDLE parameter,
//         IDirect3DBaseTexture9 *texture)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, texture %p.\n", iface, parameter, texture);
//
//     if (param && !param->element_count
//             && (param->type == D3DXPT_TEXTURE || param->type == D3DXPT_TEXTURE1D
//             || param->type == D3DXPT_TEXTURE2D || param->type ==  D3DXPT_TEXTURE3D
//             || param->type == D3DXPT_TEXTURECUBE))
//     {
//         IDirect3DBaseTexture9 **data = param_get_data_and_dirtify(effect, param,
//                 sizeof(void *), texture != *(IDirect3DBaseTexture9 **)param->data);
//         IDirect3DBaseTexture9 *old_texture = *data;
//
//         *data = texture;
//
//         if (texture == old_texture)
//             return D3D_OK;
//
//         if (texture)
//             IDirect3DBaseTexture9_AddRef(texture);
//         if (old_texture)
//             IDirect3DBaseTexture9_Release(old_texture);
//
//         return D3D_OK;
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetTexture(ID3DXEffect *iface, D3DXHANDLE parameter,
//         IDirect3DBaseTexture9 **texture)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, texture %p.\n", iface, parameter, texture);
//
//     if (texture && param && !param->element_count
//             && (param->type == D3DXPT_TEXTURE || param->type == D3DXPT_TEXTURE1D
//             || param->type == D3DXPT_TEXTURE2D || param->type ==  D3DXPT_TEXTURE3D
//             || param->type == D3DXPT_TEXTURECUBE))
//     {
//         *texture = *(IDirect3DBaseTexture9 **)param->data;
//         if (*texture)
//             IDirect3DBaseTexture9_AddRef(*texture);
//         TRACE("Returning %p.\n", *texture);
//         return D3D_OK;
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetPixelShader(ID3DXEffect *iface, D3DXHANDLE parameter,
//         IDirect3DPixelShader9 **shader)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, shader %p.\n", iface, parameter, shader);
//
//     if (shader && param && !param->element_count && param->type == D3DXPT_PIXELSHADER)
//     {
//         if ((*shader = *(IDirect3DPixelShader9 **)param->data))
//             IDirect3DPixelShader9_AddRef(*shader);
//         TRACE("Returning %p.\n", *shader);
//         return D3D_OK;
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_GetVertexShader(ID3DXEffect *iface, D3DXHANDLE parameter,
//         IDirect3DVertexShader9 **shader)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, shader %p.\n", iface, parameter, shader);
//
//     if (shader && param && !param->element_count && param->type == D3DXPT_VERTEXSHADER)
//     {
//         if ((*shader = *(IDirect3DVertexShader9 **)param->data))
//             IDirect3DVertexShader9_AddRef(*shader);
//         TRACE("Returning %p.\n", *shader);
//         return D3D_OK;
//     }
//
//     WARN("Parameter not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetArrayRange(ID3DXEffect *iface, D3DXHANDLE parameter, UINT start, UINT end)
// {
//     FIXME("iface %p, parameter %p, start %u, end %u stub.\n", iface, parameter, start, end);
//
//     return E_NOTIMPL;
// }
//
// /*** ID3DXEffect methods ***/
// static HRESULT WINAPI d3dx_effect_GetPool(ID3DXEffect *iface, ID3DXEffectPool **pool)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//
//     TRACE("iface %p, pool %p.\n", effect, pool);
//
//     if (!pool)
//     {
//         WARN("Invalid argument supplied.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     *pool = NULL;
//     if (effect->pool)
//     {
//         *pool = &effect->pool->ID3DXEffectPool_iface;
//         (*pool)->lpVtbl->AddRef(*pool);
//     }
//
//     TRACE("Returning pool %p.\n", *pool);
//
//     return S_OK;
// }
//
// static HRESULT WINAPI d3dx_effect_SetTechnique(ID3DXEffect *iface, D3DXHANDLE technique)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_technique *tech = get_valid_technique(effect, technique);
//
//     TRACE("iface %p, technique %p\n", iface, technique);
//
//     if (tech)
//     {
//         effect->active_technique = tech;
//         TRACE("Technique %p\n", tech);
//         return D3D_OK;
//     }
//
//     WARN("Technique not found.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_GetCurrentTechnique(ID3DXEffect *iface)
// {
//     struct d3dx_effect *This = impl_from_ID3DXEffect(iface);
//
//     TRACE("iface %p\n", This);
//
//     return get_technique_handle(This->active_technique);
// }
//
// static HRESULT WINAPI d3dx_effect_ValidateTechnique(ID3DXEffect *iface, D3DXHANDLE technique)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_technique *tech = get_valid_technique(effect, technique);
//     HRESULT ret = D3D_OK;
//     unsigned int i, j;
//
//     FIXME("iface %p, technique %p semi-stub.\n", iface, technique);
//
//     if (!tech)
//     {
//         ret = D3DERR_INVALIDCALL;
//         goto done;
//     }
//     for (i = 0; i < tech->pass_count; ++i)
//     {
//         struct d3dx_pass *pass = &tech->passes[i];
//
//         for (j = 0; j < pass->state_count; ++j)
//         {
//             struct d3dx_state *state = &pass->states[j];
//
//             if (state_table[state->operation].class == SC_VERTEXSHADER
//                     || state_table[state->operation].class == SC_PIXELSHADER)
//             {
//                 struct d3dx_parameter *param;
//                 void *param_value;
//                 BOOL param_dirty;
//                 HRESULT hr;
//
//                 if (FAILED(hr = d3dx9_get_param_value_ptr(pass, &pass->states[j], &param_value, &param,
//                         FALSE, &param_dirty)))
//                     return hr;
//
//                 if (param->object_id && effect->objects[param->object_id].creation_failed)
//                 {
//                     ret = E_FAIL;
//                     goto done;
//                 }
//             }
//         }
//     }
// done:
//     TRACE("Returning %#lx.\n", ret);
//     return ret;
// }
//
// static HRESULT WINAPI d3dx_effect_FindNextValidTechnique(ID3DXEffect *iface, D3DXHANDLE technique,
//         D3DXHANDLE *next_technique)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_technique *prev_tech, *tech;
//     unsigned int i;
//
//     TRACE("iface %p, technique %p, next_technique %p.\n", iface, technique, next_technique);
//
//     if (technique)
//     {
//         if (!(prev_tech = get_valid_technique(effect, technique)))
//             return D3DERR_INVALIDCALL;
//
//         for (i = 0; i < effect->technique_count; ++i)
//         {
//             tech = &effect->techniques[i];
//             if (tech == prev_tech)
//             {
//                 ++i;
//                 break;
//             }
//         }
//     }
//     else
//     {
//         i = 0;
//     }
//
//     for (; i < effect->technique_count; ++i)
//     {
//         tech = &effect->techniques[i];
//         if (SUCCEEDED(d3dx_effect_ValidateTechnique(iface, get_technique_handle(tech))))
//         {
//             *next_technique = get_technique_handle(tech);
//             return D3D_OK;
//         }
//     }
//
//     *next_technique = NULL;
//     return S_FALSE;
// }
//
// static BOOL walk_parameter_dep(struct d3dx_parameter *param, walk_parameter_dep_func param_func,
//         void *data);
//
// static BOOL walk_param_eval_dep(struct d3dx_param_eval *param_eval, walk_parameter_dep_func param_func,
//         void *data)
// {
//     struct d3dx_parameter **params;
//     unsigned int i, param_count;
//
//     if (!param_eval)
//         return FALSE;
//
//     params = param_eval->shader_inputs.inputs_param;
//     param_count = param_eval->shader_inputs.input_count;
//     for (i = 0; i < param_count; ++i)
//     {
//         if (walk_parameter_dep(params[i], param_func, data))
//             return TRUE;
//     }
//
//     params = param_eval->pres.inputs.inputs_param;
//     param_count = param_eval->pres.inputs.input_count;
//     for (i = 0; i < param_count; ++i)
//     {
//         if (walk_parameter_dep(params[i], param_func, data))
//             return TRUE;
//     }
//     return FALSE;
// }
//
// static BOOL walk_state_dep(struct d3dx_state *state, walk_parameter_dep_func param_func,
//         void *data)
// {
//     if (state->type == ST_CONSTANT && is_param_type_sampler(state->parameter.type))
//     {
//         if (walk_parameter_dep(&state->parameter, param_func, data))
//             return TRUE;
//     }
//     else if (state->type == ST_ARRAY_SELECTOR || state->type == ST_PARAMETER)
//     {
//         if (walk_parameter_dep(state->referenced_param, param_func, data))
//             return TRUE;
//     }
//     return walk_param_eval_dep(state->parameter.param_eval, param_func, data);
// }
//
// static BOOL walk_parameter_dep(struct d3dx_parameter *param, walk_parameter_dep_func param_func,
//         void *data)
// {
//     unsigned int i;
//     unsigned int member_count;
//
//     param = &param->top_level_param->param;
//     if (param_func(data, param))
//         return TRUE;
//
//     if (walk_param_eval_dep(param->param_eval, param_func, data))
//         return TRUE;
//
//     if (param->class == D3DXPC_OBJECT && is_param_type_sampler(param->type))
//     {
//         struct d3dx_sampler *sampler;
//         unsigned int sampler_idx;
//         unsigned int samplers_count = max(param->element_count, 1);
//
//         for (sampler_idx = 0; sampler_idx < samplers_count; ++sampler_idx)
//         {
//             sampler = param->element_count ? param->members[sampler_idx].data : param->data;
//             for (i = 0; i < sampler->state_count; ++i)
//             {
//                 if (walk_state_dep(&sampler->states[i], param_func, data))
//                     return TRUE;
//             }
//         }
//         return FALSE;
//     }
//
//     member_count = param->element_count ? param->element_count : param->member_count;
//     for (i = 0; i < member_count; ++i)
//     {
//         if (walk_param_eval_dep(param->members[i].param_eval, param_func, data))
//             return TRUE;
//     }
//
//     return FALSE;
// }
//
// static BOOL is_parameter_used(struct d3dx_parameter *param, struct d3dx_technique *tech)
// {
//     unsigned int i, j;
//     struct d3dx_pass *pass;
//
//     if (!tech || !param)
//         return FALSE;
//
//     for (i = 0; i < tech->pass_count; ++i)
//     {
//         pass = &tech->passes[i];
//         for (j = 0; j < pass->state_count; ++j)
//         {
//             if (walk_state_dep(&pass->states[j], is_same_parameter, param))
//                 return TRUE;
//         }
//     }
//     return FALSE;
// }
//
// static BOOL WINAPI d3dx_effect_IsParameterUsed(ID3DXEffect *iface, D3DXHANDLE parameter, D3DXHANDLE technique)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//     struct d3dx_technique *tech = get_valid_technique(effect, technique);
//     BOOL ret;
//
//     TRACE("iface %p, parameter %p, technique %p.\n", iface, parameter, technique);
//     TRACE("param %p, name %s, tech %p.\n", param, param ? debugstr_a(param->name) : "", tech);
//
//     ret = is_parameter_used(param, tech);
//     TRACE("Returning %#x.\n", ret);
//     return ret;
// }
//
// static HRESULT WINAPI d3dx_effect_Begin(ID3DXEffect *iface, UINT *passes, DWORD flags)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_technique *technique = effect->active_technique;
//
//     TRACE("iface %p, passes %p, flags %#lx.\n", iface, passes, flags);
//
//     if (technique)
//     {
//         if (flags & ~(D3DXFX_DONOTSAVESTATE | D3DXFX_DONOTSAVESAMPLERSTATE | D3DXFX_DONOTSAVESHADERSTATE))
//             WARN("Invalid flags %#lx specified.\n", flags);
//
//         if (flags & D3DXFX_DONOTSAVESTATE)
//         {
//             TRACE("State capturing disabled.\n");
//         }
//         else
//         {
//             HRESULT hr;
//             unsigned int i;
//
//             if (!technique->saved_state)
//             {
//                 ID3DXEffectStateManager *manager;
//
//                 manager = effect->manager;
//                 effect->manager = NULL;
//                 if (FAILED(hr = IDirect3DDevice9_BeginStateBlock(effect->device)))
//                     ERR("BeginStateBlock failed, hr %#lx.\n", hr);
//                 for (i = 0; i < technique->pass_count; i++)
//                     d3dx9_apply_pass_states(effect, &technique->passes[i], TRUE);
//                 if (FAILED(hr = IDirect3DDevice9_EndStateBlock(effect->device, &technique->saved_state)))
//                     ERR("EndStateBlock failed, hr %#lx.\n", hr);
//                 effect->manager = manager;
//             }
//             if (FAILED(hr = IDirect3DStateBlock9_Capture(technique->saved_state)))
//                 ERR("StateBlock Capture failed, hr %#lx.\n", hr);
//         }
//
//         if (passes)
//             *passes = technique->pass_count;
//         effect->started = TRUE;
//         effect->begin_flags = flags;
//
//         return D3D_OK;
//     }
//
//     WARN("Invalid argument supplied.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_BeginPass(ID3DXEffect *iface, UINT pass)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_technique *technique = effect->active_technique;
//
//     TRACE("iface %p, pass %u\n", effect, pass);
//
//     if (!effect->started)
//     {
//         WARN("Effect is not started, returning D3DERR_INVALIDCALL.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (technique && pass < technique->pass_count && !effect->active_pass)
//     {
//         HRESULT hr;
//
//         memset(effect->current_light, 0, sizeof(effect->current_light));
//         memset(&effect->current_material, 0, sizeof(effect->current_material));
//
//         if (SUCCEEDED(hr = d3dx9_apply_pass_states(effect, &technique->passes[pass], TRUE)))
//             effect->active_pass = &technique->passes[pass];
//         return hr;
//     }
//
//     WARN("Invalid argument supplied.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_CommitChanges(ID3DXEffect *iface)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     if (!effect->active_pass)
//     {
//         WARN("Called without an active pass.\n");
//         return D3D_OK;
//     }
//     return d3dx9_apply_pass_states(effect, effect->active_pass, FALSE);
// }
//
// static HRESULT WINAPI d3dx_effect_EndPass(ID3DXEffect *iface)
// {
//     struct d3dx_effect *This = impl_from_ID3DXEffect(iface);
//
//     TRACE("iface %p\n", This);
//
//     if (This->active_pass)
//     {
//          This->active_pass = NULL;
//          return D3D_OK;
//     }
//
//     WARN("Invalid call.\n");
//
//     return D3DERR_INVALIDCALL;
// }
//
// static HRESULT WINAPI d3dx_effect_End(ID3DXEffect *iface)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_technique *technique = effect->active_technique;
//
//     TRACE("iface %p.\n", iface);
//
//     if (!effect->started)
//         return D3D_OK;
//
//     if (effect->begin_flags & D3DXFX_DONOTSAVESTATE)
//     {
//         TRACE("State restoring disabled.\n");
//     }
//     else
//     {
//         HRESULT hr;
//
//         if (technique && technique->saved_state)
//         {
//             if (FAILED(hr = IDirect3DStateBlock9_Apply(technique->saved_state)))
//                 ERR("State block apply failed, hr %#lx.\n", hr);
//         }
//         else
//             ERR("No saved state.\n");
//     }
//
//     effect->started = FALSE;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx_effect_GetDevice(ID3DXEffect *iface, struct IDirect3DDevice9 **device)
// {
//     struct d3dx_effect *This = impl_from_ID3DXEffect(iface);
//
//     TRACE("iface %p, device %p\n", This, device);
//
//     if (!device)
//     {
//         WARN("Invalid argument supplied.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     IDirect3DDevice9_AddRef(This->device);
//
//     *device = This->device;
//
//     TRACE("Returning device %p\n", *device);
//
//     return S_OK;
// }
//
// static BOOL param_on_lost_device(void *data, struct d3dx_parameter *param)
// {
//     struct IDirect3DVolumeTexture9 *volume_texture;
//     struct IDirect3DCubeTexture9 *cube_texture;
//     struct IDirect3DTexture9 *texture;
//     D3DSURFACE_DESC surface_desc;
//     D3DVOLUME_DESC volume_desc;
//
//     if (param->class == D3DXPC_OBJECT && !param->element_count)
//     {
//         switch (param->type)
//         {
//             case D3DXPT_TEXTURE:
//             case D3DXPT_TEXTURE1D:
//             case D3DXPT_TEXTURE2D:
//                 texture = *(IDirect3DTexture9 **)param->data;
//                 if (!texture)
//                     return FALSE;
//                 IDirect3DTexture9_GetLevelDesc(texture, 0, &surface_desc);
//                 if (surface_desc.Pool != D3DPOOL_DEFAULT)
//                     return FALSE;
//                 break;
//             case D3DXPT_TEXTURE3D:
//                 volume_texture = *(IDirect3DVolumeTexture9 **)param->data;
//                 if (!volume_texture)
//                     return FALSE;
//                 IDirect3DVolumeTexture9_GetLevelDesc(volume_texture, 0, &volume_desc);
//                 if (volume_desc.Pool != D3DPOOL_DEFAULT)
//                     return FALSE;
//                 break;
//             case D3DXPT_TEXTURECUBE:
//                 cube_texture = *(IDirect3DCubeTexture9 **)param->data;
//                 if (!cube_texture)
//                     return FALSE;
//                 IDirect3DCubeTexture9_GetLevelDesc(cube_texture, 0, &surface_desc);
//                 if (surface_desc.Pool != D3DPOOL_DEFAULT)
//                     return FALSE;
//                 break;
//             default:
//                 return FALSE;
//         }
//         IUnknown_Release(*(IUnknown **)param->data);
//         *(IUnknown **)param->data = NULL;
//     }
//     return FALSE;
// }
//
// static HRESULT WINAPI d3dx_effect_OnLostDevice(ID3DXEffect *iface)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     unsigned int i;
//
//     TRACE("iface %p.\n", iface);
//
//     for (i = 0; i < effect->params.count; ++i)
//         walk_parameter_tree(&effect->params.parameters[i].param, param_on_lost_device, NULL);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx_effect_OnResetDevice(ID3DXEffect *iface)
// {
//     struct d3dx_effect *This = impl_from_ID3DXEffect(iface);
//
//     FIXME("(%p)->(): stub\n", This);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI d3dx_effect_SetStateManager(ID3DXEffect *iface, ID3DXEffectStateManager *manager)
// {
//     struct d3dx_effect *This = impl_from_ID3DXEffect(iface);
//
//     TRACE("iface %p, manager %p\n", This, manager);
//
//     if (manager) IUnknown_AddRef(manager);
//     if (This->manager) IUnknown_Release(This->manager);
//
//     This->manager = manager;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx_effect_GetStateManager(ID3DXEffect *iface, ID3DXEffectStateManager **manager)
// {
//     struct d3dx_effect *This = impl_from_ID3DXEffect(iface);
//
//     TRACE("iface %p, manager %p\n", This, manager);
//
//     if (!manager)
//     {
//         WARN("Invalid argument supplied.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (This->manager) IUnknown_AddRef(This->manager);
//     *manager = This->manager;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx_effect_BeginParameterBlock(ID3DXEffect *iface)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     if (effect->current_parameter_block)
//     {
//         WARN("Parameter block is already started.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (!(effect->current_parameter_block = calloc(1, sizeof(*effect->current_parameter_block))))
//         return E_OUTOFMEMORY;
//     memcpy(effect->current_parameter_block->magic_string, parameter_block_magic_string,
//             sizeof(parameter_block_magic_string));
//     effect->current_parameter_block->effect = effect;
//
//     return D3D_OK;
// }
//
// static D3DXHANDLE WINAPI d3dx_effect_EndParameterBlock(ID3DXEffect *iface)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter_block *ret;
//     BYTE *new_buffer;
//
//     TRACE("iface %p.\n", iface);
//
//     if (!effect->current_parameter_block)
//     {
//         WARN("No active parameter block.\n");
//         return NULL;
//     }
//     ret = effect->current_parameter_block;
//
//     new_buffer = realloc(ret->buffer, ret->offset);
//     if (new_buffer)
//         ret->buffer = new_buffer;
//     ret->size = ret->offset;
//
//     effect->current_parameter_block = NULL;
//     list_add_tail(&effect->parameter_block_list, &ret->entry);
//     return (D3DXHANDLE)ret;
// }
//
// static HRESULT WINAPI d3dx_effect_ApplyParameterBlock(ID3DXEffect *iface, D3DXHANDLE parameter_block)
// {
//     struct d3dx_parameter_block *block = get_valid_parameter_block(parameter_block);
//     struct d3dx_recorded_parameter *record;
//
//     TRACE("iface %p, parameter_block %p.\n", iface, parameter_block);
//
//     if (!block || !block->offset)
//         return D3DERR_INVALIDCALL;
//
//     record = (struct d3dx_recorded_parameter *)block->buffer;
//     while ((BYTE *)record < block->buffer + block->offset)
//     {
//         set_value(record->param, record + 1, record->bytes,
//                 param_get_data_and_dirtify(block->effect, record->param, record->bytes, TRUE));
//         record = (struct d3dx_recorded_parameter *)((BYTE *)record + get_recorded_parameter_size(record));
//     }
//     assert((BYTE *)record == block->buffer + block->offset);
//     return D3D_OK;
// }
//
// #if D3DX_SDK_VERSION >= 26
// static HRESULT WINAPI d3dx_effect_DeleteParameterBlock(ID3DXEffect *iface, D3DXHANDLE parameter_block)
// {
//     struct d3dx_parameter_block *block = get_valid_parameter_block(parameter_block);
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter_block *b;
//
//     TRACE("iface %p, parameter_block %p.\n", iface, parameter_block);
//
//     if (!block)
//         return D3DERR_INVALIDCALL;
//
//     LIST_FOR_EACH_ENTRY(b, &effect->parameter_block_list, struct d3dx_parameter_block, entry)
//     {
//         if (b == block)
//         {
//             list_remove(&b->entry);
//             free_parameter_block(b);
//             return D3D_OK;
//         }
//     }
//
//     WARN("Block is not found in issued block list, not freeing memory.\n");
//     return D3DERR_INVALIDCALL;
// }
// #endif
//
// static bool copy_parameter(struct d3dx_effect *dst_effect, const struct d3dx_effect *src_effect,
//         struct d3dx_parameter *dst, const struct d3dx_parameter *src)
// {
//     IUnknown *iface;
//
//     if ((src->flags & PARAMETER_FLAG_SHARED) && dst_effect->pool)
//         return true;
//
//     switch (src->type)
//     {
//         case D3DXPT_VOID:
//         case D3DXPT_BOOL:
//         case D3DXPT_INT:
//         case D3DXPT_FLOAT:
//             memcpy(dst->data, src->data, src->bytes);
//             break;
//
//         case D3DXPT_STRING:
//             free(*(char **)dst->data);
//             if (!(*(char **)dst->data = strdup(*(char **)src->data)))
//                 return false;
//             break;
//
//         case D3DXPT_TEXTURE:
//         case D3DXPT_TEXTURE1D:
//         case D3DXPT_TEXTURE2D:
//         case D3DXPT_TEXTURE3D:
//         case D3DXPT_TEXTURECUBE:
//         case D3DXPT_PIXELSHADER:
//         case D3DXPT_VERTEXSHADER:
//             iface = *(IUnknown **)src->data;
//             if (src_effect->device == dst_effect->device && iface)
//             {
//                 if (*(IUnknown **)dst->data)
//                     IUnknown_Release(*(IUnknown **)dst->data);
//                 IUnknown_AddRef(iface);
//                 *(IUnknown **)dst->data = iface;
//             }
//             break;
//
//         case D3DXPT_SAMPLER:
//         case D3DXPT_SAMPLER1D:
//         case D3DXPT_SAMPLER2D:
//         case D3DXPT_SAMPLER3D:
//         case D3DXPT_SAMPLERCUBE:
//             /* Nothing to do; these parameters are not mutable and cannot be
//              * retrieved using API calls. */
//             break;
//
//         default:
//             FIXME("Unhandled parameter type %#x.\n", src->type);
//     }
//
//     return true;
// }
//
// static HRESULT WINAPI d3dx_effect_CloneEffect(ID3DXEffect *iface, IDirect3DDevice9 *device, ID3DXEffect **out)
// {
//     struct d3dx_effect *src = impl_from_ID3DXEffect(iface);
//     struct d3dx_effect *dst;
//     unsigned int i, j, k;
//     HRESULT hr;
//
//     TRACE("iface %p, device %p, out %p.\n", iface, device, out);
//
//     if (!out)
//         return D3DERR_INVALIDCALL;
//
//     if (src->flags & D3DXFX_NOT_CLONEABLE)
//         return E_FAIL;
//
//     if (!device)
//         return D3DERR_INVALIDCALL;
//
//     if (!(dst = calloc(1, sizeof(*dst))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = d3dx9_effect_init_from_binary(dst, device, src->source, src->source_size,
//             src->flags, &src->pool->ID3DXEffectPool_iface, src->skip_constants_string)))
//     {
//         free(dst);
//         return hr;
//     }
//
//     for (i = 0; i < src->params.count; ++i)
//     {
//         const struct d3dx_top_level_parameter *src_param = &src->params.parameters[i];
//         struct d3dx_top_level_parameter *dst_param = &dst->params.parameters[i];
//
//         copy_parameter(dst, src, &dst_param->param, &src_param->param);
//         for (j = 0; j < src_param->annotation_count; ++j)
//             copy_parameter(dst, src, &dst_param->annotations[j], &src_param->annotations[j]);
//     }
//
//     for (i = 0; i < src->technique_count; ++i)
//     {
//         const struct d3dx_technique *src_technique = &src->techniques[i];
//         struct d3dx_technique *dst_technique = &dst->techniques[i];
//
//         for (j = 0; j < src_technique->annotation_count; ++j)
//             copy_parameter(dst, src, &dst_technique->annotations[j], &src_technique->annotations[j]);
//
//         for (j = 0; j < src_technique->pass_count; ++j)
//         {
//             const struct d3dx_pass *src_pass = &src_technique->passes[j];
//             struct d3dx_pass *dst_pass = &dst_technique->passes[j];
//
//             for (k = 0; k < src_pass->annotation_count; ++k)
//                 copy_parameter(dst, src, &dst_pass->annotations[k], &src_pass->annotations[k]);
//         }
//     }
//
//     *out = &dst->ID3DXEffect_iface;
//     TRACE("Created effect %p.\n", dst);
//     return D3D_OK;
// }
//
// #if D3DX_SDK_VERSION >= 27
// static HRESULT WINAPI d3dx_effect_SetRawValue(ID3DXEffect *iface, D3DXHANDLE parameter, const void *data,
//         UINT byte_offset, UINT bytes)
// {
//     struct d3dx_effect *effect = impl_from_ID3DXEffect(iface);
//     struct d3dx_parameter *param = get_valid_parameter(effect, parameter);
//
//     TRACE("iface %p, parameter %p, data %p, byte_offset %u, bytes %u.\n", iface, parameter, data, byte_offset, bytes);
//
//     if (!param)
//     {
//         WARN("Invalid parameter %p specified.\n", parameter);
//         return D3DERR_INVALIDCALL;
//     }
//
//     switch (param->class)
//     {
//         case D3DXPC_VECTOR:
//         {
//             uint8_t *dst_data;
//
//             if (param->columns != 4)
//             {
//                 FIXME("Vec%u parameters are currently unsupported.\n", param->columns);
//                 return E_NOTIMPL;
//             }
//
//             if ((byte_offset + bytes) > param->bytes)
//             {
//                 FIXME("Writing adjacent parameters is currently unsupported.\n");
//                 return E_NOTIMPL;
//             }
//
//             dst_data = param_get_data_and_dirtify(effect, param, !byte_offset ? bytes : param->bytes, TRUE);
//             memcpy(dst_data + byte_offset, data, bytes);
//             break;
//         }
//
//         case D3DXPC_MATRIX_ROWS:
//         {
//             D3DXMATRIX *dst_elem;
//             uint8_t *dst_data;
//             unsigned int i;
//
//             if (param->columns != 4 || param->rows != 4)
//             {
//                 FIXME("%ux%u matrix parameters are currently unsupported.\n", param->rows, param->columns);
//                 return E_NOTIMPL;
//             }
//
//             if (byte_offset & 0x3f || bytes & 0x3f)
//             {
//                 FIXME("Partial matrix updates are currently unsupported.\n");
//                 return E_NOTIMPL;
//             }
//
//             if ((byte_offset + bytes) > param->bytes)
//             {
//                 FIXME("Writing adjacent parameters is currently unsupported.\n");
//                 return E_NOTIMPL;
//             }
//
//             dst_data = param_get_data_and_dirtify(effect, param, !byte_offset ? bytes : param->bytes, TRUE);
//             dst_elem = (D3DXMATRIX *)(dst_data + byte_offset);
//             for (i = 0; i < (bytes / sizeof(D3DXMATRIX)); ++i)
//                 D3DXMatrixTranspose(&dst_elem[i], &((const D3DXMATRIX *)data)[i]);
//             break;
//         }
//
//         default:
//             FIXME("Unhandled parameter class %s.\n", debug_d3dxparameter_class(param->class));
//             return E_NOTIMPL;
//     }
//
//     return D3D_OK;
// }
// #endif
//
// static const struct ID3DXEffectVtbl ID3DXEffect_Vtbl =
// {
//     /*** IUnknown methods ***/
//     d3dx_effect_QueryInterface,
//     d3dx_effect_AddRef,
//     d3dx_effect_Release,
//     /*** ID3DXBaseEffect methods ***/
//     d3dx_effect_GetDesc,
//     d3dx_effect_GetParameterDesc,
//     d3dx_effect_GetTechniqueDesc,
//     d3dx_effect_GetPassDesc,
//     d3dx_effect_GetFunctionDesc,
//     d3dx_effect_GetParameter,
//     d3dx_effect_GetParameterByName,
//     d3dx_effect_GetParameterBySemantic,
//     d3dx_effect_GetParameterElement,
//     d3dx_effect_GetTechnique,
//     d3dx_effect_GetTechniqueByName,
//     d3dx_effect_GetPass,
//     d3dx_effect_GetPassByName,
//     d3dx_effect_GetFunction,
//     d3dx_effect_GetFunctionByName,
//     d3dx_effect_GetAnnotation,
//     d3dx_effect_GetAnnotationByName,
//     d3dx_effect_SetValue,
//     d3dx_effect_GetValue,
//     d3dx_effect_SetBool,
//     d3dx_effect_GetBool,
//     d3dx_effect_SetBoolArray,
//     d3dx_effect_GetBoolArray,
//     d3dx_effect_SetInt,
//     d3dx_effect_GetInt,
//     d3dx_effect_SetIntArray,
//     d3dx_effect_GetIntArray,
//     d3dx_effect_SetFloat,
//     d3dx_effect_GetFloat,
//     d3dx_effect_SetFloatArray,
//     d3dx_effect_GetFloatArray,
//     d3dx_effect_SetVector,
//     d3dx_effect_GetVector,
//     d3dx_effect_SetVectorArray,
//     d3dx_effect_GetVectorArray,
//     d3dx_effect_SetMatrix,
//     d3dx_effect_GetMatrix,
//     d3dx_effect_SetMatrixArray,
//     d3dx_effect_GetMatrixArray,
//     d3dx_effect_SetMatrixPointerArray,
//     d3dx_effect_GetMatrixPointerArray,
//     d3dx_effect_SetMatrixTranspose,
//     d3dx_effect_GetMatrixTranspose,
//     d3dx_effect_SetMatrixTransposeArray,
//     d3dx_effect_GetMatrixTransposeArray,
//     d3dx_effect_SetMatrixTransposePointerArray,
//     d3dx_effect_GetMatrixTransposePointerArray,
//     d3dx_effect_SetString,
//     d3dx_effect_GetString,
//     d3dx_effect_SetTexture,
//     d3dx_effect_GetTexture,
//     d3dx_effect_GetPixelShader,
//     d3dx_effect_GetVertexShader,
//     d3dx_effect_SetArrayRange,
//     /*** ID3DXEffect methods ***/
//     d3dx_effect_GetPool,
//     d3dx_effect_SetTechnique,
//     d3dx_effect_GetCurrentTechnique,
//     d3dx_effect_ValidateTechnique,
//     d3dx_effect_FindNextValidTechnique,
//     d3dx_effect_IsParameterUsed,
//     d3dx_effect_Begin,
//     d3dx_effect_BeginPass,
//     d3dx_effect_CommitChanges,
//     d3dx_effect_EndPass,
//     d3dx_effect_End,
//     d3dx_effect_GetDevice,
//     d3dx_effect_OnLostDevice,
//     d3dx_effect_OnResetDevice,
//     d3dx_effect_SetStateManager,
//     d3dx_effect_GetStateManager,
//     d3dx_effect_BeginParameterBlock,
//     d3dx_effect_EndParameterBlock,
//     d3dx_effect_ApplyParameterBlock,
// #if D3DX_SDK_VERSION >= 26
//     d3dx_effect_DeleteParameterBlock,
// #endif
//     d3dx_effect_CloneEffect,
// #if D3DX_SDK_VERSION >= 27
//     d3dx_effect_SetRawValue
// #endif
// };
//
// static inline struct ID3DXEffectCompilerImpl *impl_from_ID3DXEffectCompiler(ID3DXEffectCompiler *iface)
// {
//     return CONTAINING_RECORD(iface, struct ID3DXEffectCompilerImpl, ID3DXEffectCompiler_iface);
// }
//
// /*** IUnknown methods ***/
// static HRESULT WINAPI ID3DXEffectCompilerImpl_QueryInterface(ID3DXEffectCompiler *iface, REFIID riid, void **object)
// {
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_IUnknown)
//             || IsEqualGUID(riid, &IID_ID3DXEffectCompiler))
//     {
//         iface->lpVtbl->AddRef(iface);
//         *object = iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI ID3DXEffectCompilerImpl_AddRef(ID3DXEffectCompiler *iface)
// {
//     struct ID3DXEffectCompilerImpl *compiler = impl_from_ID3DXEffectCompiler(iface);
//     ULONG refcount = InterlockedIncrement(&compiler->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", iface, refcount);
//
//     return refcount;
// }
//
// static ULONG WINAPI ID3DXEffectCompilerImpl_Release(ID3DXEffectCompiler *iface)
// {
//     struct ID3DXEffectCompilerImpl *compiler = impl_from_ID3DXEffectCompiler(iface);
//     ULONG refcount = InterlockedDecrement(&compiler->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", iface, refcount);
//
//     if (!refcount)
//     {
//         free(compiler);
//     }
//
//     return refcount;
// }
//
// /*** ID3DXBaseEffect methods ***/
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetDesc(ID3DXEffectCompiler *iface, D3DXEFFECT_DESC *desc)
// {
//     FIXME("iface %p, desc %p stub!\n", iface, desc);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetParameterDesc(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, D3DXPARAMETER_DESC *desc)
// {
//     FIXME("iface %p, parameter %p, desc %p stub!\n", iface, parameter, desc);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetTechniqueDesc(ID3DXEffectCompiler *iface,
//         D3DXHANDLE technique, D3DXTECHNIQUE_DESC *desc)
// {
//     FIXME("iface %p, technique %p, desc %p stub!\n", iface, technique, desc);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetPassDesc(ID3DXEffectCompiler *iface,
//         D3DXHANDLE pass, D3DXPASS_DESC *desc)
// {
//     FIXME("iface %p, pass %p, desc %p stub!\n", iface, pass, desc);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetFunctionDesc(ID3DXEffectCompiler *iface,
//         D3DXHANDLE shader, D3DXFUNCTION_DESC *desc)
// {
//     FIXME("iface %p, shader %p, desc %p stub!\n", iface, shader, desc);
//
//     return E_NOTIMPL;
// }
//
// static D3DXHANDLE WINAPI ID3DXEffectCompilerImpl_GetParameter(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, UINT index)
// {
//     FIXME("iface %p, parameter %p, index %u stub!\n", iface, parameter, index);
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI ID3DXEffectCompilerImpl_GetParameterByName(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const char *name)
// {
//     FIXME("iface %p, parameter %p, name %s stub!\n", iface, parameter, debugstr_a(name));
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI ID3DXEffectCompilerImpl_GetParameterBySemantic(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const char *semantic)
// {
//     FIXME("iface %p, parameter %p, semantic %s stub!\n", iface, parameter, debugstr_a(semantic));
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI ID3DXEffectCompilerImpl_GetParameterElement(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, UINT index)
// {
//     FIXME("iface %p, parameter %p, index %u stub!\n", iface, parameter, index);
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI ID3DXEffectCompilerImpl_GetTechnique(ID3DXEffectCompiler *iface, UINT index)
// {
//     FIXME("iface %p, index %u stub!\n", iface, index);
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI ID3DXEffectCompilerImpl_GetTechniqueByName(ID3DXEffectCompiler *iface, const char *name)
// {
//     FIXME("iface %p, name %s stub!\n", iface, debugstr_a(name));
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI ID3DXEffectCompilerImpl_GetPass(ID3DXEffectCompiler *iface, D3DXHANDLE technique, UINT index)
// {
//     FIXME("iface %p, technique %p, index %u stub!\n", iface, technique, index);
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI ID3DXEffectCompilerImpl_GetPassByName(ID3DXEffectCompiler *iface,
//         D3DXHANDLE technique, const char *name)
// {
//     FIXME("iface %p, technique %p, name %s stub!\n", iface, technique, debugstr_a(name));
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI ID3DXEffectCompilerImpl_GetFunction(ID3DXEffectCompiler *iface, UINT index)
// {
//     FIXME("iface %p, index %u stub!\n", iface, index);
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI ID3DXEffectCompilerImpl_GetFunctionByName(ID3DXEffectCompiler *iface, const char *name)
// {
//     FIXME("iface %p, name %s stub!\n", iface, debugstr_a(name));
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI ID3DXEffectCompilerImpl_GetAnnotation(ID3DXEffectCompiler *iface,
//         D3DXHANDLE object, UINT index)
// {
//     FIXME("iface %p, object %p, index %u stub!\n", iface, object, index);
//
//     return NULL;
// }
//
// static D3DXHANDLE WINAPI ID3DXEffectCompilerImpl_GetAnnotationByName(ID3DXEffectCompiler *iface,
//         D3DXHANDLE object, const char *name)
// {
//     FIXME("iface %p, object %p, name %s stub!\n", iface, object, debugstr_a(name));
//
//     return NULL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetValue(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const void *data, UINT bytes)
// {
//     FIXME("iface %p, parameter %p, data %p, bytes %u stub!\n", iface, parameter, data, bytes);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetValue(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, void *data, UINT bytes)
// {
//     FIXME("iface %p, parameter %p, data %p, bytes %u stub!\n", iface, parameter, data, bytes);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetBool(ID3DXEffectCompiler *iface, D3DXHANDLE parameter, BOOL b)
// {
//     FIXME("iface %p, parameter %p, b %#x stub!\n", iface, parameter, b);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetBool(ID3DXEffectCompiler *iface, D3DXHANDLE parameter, BOOL *b)
// {
//     FIXME("iface %p, parameter %p, b %p stub!\n", iface, parameter, b);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetBoolArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const BOOL *b, UINT count)
// {
//     FIXME("iface %p, parameter %p, b %p, count %u stub!\n", iface, parameter, b, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetBoolArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, BOOL *b, UINT count)
// {
//     FIXME("iface %p, parameter %p, b %p, count %u stub!\n", iface, parameter, b, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetInt(ID3DXEffectCompiler *iface, D3DXHANDLE parameter, INT n)
// {
//     FIXME("iface %p, parameter %p, n %d stub!\n", iface, parameter, n);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetInt(ID3DXEffectCompiler *iface, D3DXHANDLE parameter, INT *n)
// {
//     FIXME("iface %p, parameter %p, n %p stub!\n", iface, parameter, n);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetIntArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const INT *n, UINT count)
// {
//     FIXME("iface %p, parameter %p, n %p, count %u stub!\n", iface, parameter, n, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetIntArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, INT *n, UINT count)
// {
//     FIXME("iface %p, parameter %p, n %p, count %u stub!\n", iface, parameter, n, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetFloat(ID3DXEffectCompiler *iface, D3DXHANDLE parameter, float f)
// {
//     FIXME("iface %p, parameter %p, f %.8e stub!\n", iface, parameter, f);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetFloat(ID3DXEffectCompiler *iface, D3DXHANDLE parameter, float *f)
// {
//     FIXME("iface %p, parameter %p, f %p stub!\n", iface, parameter, f);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetFloatArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const float *f, UINT count)
// {
//     FIXME("iface %p, parameter %p, f %p, count %u stub!\n", iface, parameter, f, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetFloatArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, float *f, UINT count)
// {
//     FIXME("iface %p, parameter %p, f %p, count %u stub!\n", iface, parameter, f, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetVector(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const D3DXVECTOR4 *vector)
// {
//     FIXME("iface %p, parameter %p, vector %p stub!\n", iface, parameter, vector);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetVector(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, D3DXVECTOR4 *vector)
// {
//     FIXME("iface %p, parameter %p, vector %p stub!\n", iface, parameter, vector);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetVectorArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const D3DXVECTOR4 *vector, UINT count)
// {
//     FIXME("iface %p, parameter %p, vector %p, count %u stub!\n", iface, parameter, vector, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetVectorArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, D3DXVECTOR4 *vector, UINT count)
// {
//     FIXME("iface %p, parameter %p, vector %p, count %u stub!\n", iface, parameter, vector, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetMatrix(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const D3DXMATRIX *matrix)
// {
//     FIXME("iface %p, parameter %p, matrix %p stub!\n", iface, parameter, matrix);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetMatrix(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, D3DXMATRIX *matrix)
// {
//     FIXME("iface %p, parameter %p, matrix %p stub!\n", iface, parameter, matrix);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetMatrixArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const D3DXMATRIX *matrix, UINT count)
// {
//     FIXME("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetMatrixArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, D3DXMATRIX *matrix, UINT count)
// {
//     FIXME("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetMatrixPointerArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const D3DXMATRIX **matrix, UINT count)
// {
//     FIXME("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetMatrixPointerArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, D3DXMATRIX **matrix, UINT count)
// {
//     FIXME("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetMatrixTranspose(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const D3DXMATRIX *matrix)
// {
//     FIXME("iface %p, parameter %p, matrix %p stub!\n", iface, parameter, matrix);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetMatrixTranspose(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, D3DXMATRIX *matrix)
// {
//     FIXME("iface %p, parameter %p, matrix %p stub!\n", iface, parameter, matrix);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetMatrixTransposeArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const D3DXMATRIX *matrix, UINT count)
// {
//     FIXME("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetMatrixTransposeArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, D3DXMATRIX *matrix, UINT count)
// {
//     FIXME("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetMatrixTransposePointerArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const D3DXMATRIX **matrix, UINT count)
// {
//     FIXME("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetMatrixTransposePointerArray(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, D3DXMATRIX **matrix, UINT count)
// {
//     FIXME("iface %p, parameter %p, matrix %p, count %u stub!\n", iface, parameter, matrix, count);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetString(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const char *string)
// {
//     FIXME("iface %p, parameter %p, string %s stub!\n", iface, parameter, debugstr_a(string));
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetString(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, const char **string)
// {
//     FIXME("iface %p, parameter %p, string %p stub!\n", iface, parameter, string);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetTexture(struct ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, struct IDirect3DBaseTexture9 *texture)
// {
//     FIXME("iface %p, parameter %p, texture %p stub!\n", iface, parameter, texture);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetTexture(struct ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, struct IDirect3DBaseTexture9 **texture)
// {
//     FIXME("iface %p, parameter %p, texture %p stub!\n", iface, parameter, texture);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetPixelShader(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, struct IDirect3DPixelShader9 **shader)
// {
//     FIXME("iface %p, parameter %p, shader %p stub!\n", iface, parameter, shader);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetVertexShader(struct ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, struct IDirect3DVertexShader9 **shader)
// {
//     FIXME("iface %p, parameter %p, shader %p stub!\n", iface, parameter, shader);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetArrayRange(ID3DXEffectCompiler *iface,
//         D3DXHANDLE parameter, UINT start, UINT end)
// {
//     FIXME("iface %p, parameter %p, start %u, end %u stub!\n", iface, parameter, start, end);
//
//     return E_NOTIMPL;
// }
//
// /*** ID3DXEffectCompiler methods ***/
// static HRESULT WINAPI ID3DXEffectCompilerImpl_SetLiteral(ID3DXEffectCompiler *iface, D3DXHANDLE parameter, BOOL literal)
// {
//     FIXME("iface %p, parameter %p, literal %#x stub!\n", iface, parameter, literal);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_GetLiteral(ID3DXEffectCompiler *iface, D3DXHANDLE parameter, BOOL *literal)
// {
//     FIXME("iface %p, parameter %p, literal %p stub!\n", iface, parameter, literal);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_CompileEffect(ID3DXEffectCompiler *iface, DWORD flags,
//         ID3DXBuffer **effect, ID3DXBuffer **error_msgs)
// {
//     FIXME("iface %p, flags %#lx, effect %p, error_msgs %p stub!\n", iface, flags, effect, error_msgs);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT WINAPI ID3DXEffectCompilerImpl_CompileShader(ID3DXEffectCompiler *iface, D3DXHANDLE function,
//         const char *target, DWORD flags, ID3DXBuffer **shader, ID3DXBuffer **error_msgs,
//         ID3DXConstantTable **constant_table)
// {
//     FIXME("iface %p, function %p, target %s, flags %#lx, shader %p, error_msgs %p, constant_table %p stub!\n",
//             iface, function, debugstr_a(target), flags, shader, error_msgs, constant_table);
//
//     return E_NOTIMPL;
// }
//
// static const struct ID3DXEffectCompilerVtbl ID3DXEffectCompiler_Vtbl =
// {
//     /*** IUnknown methods ***/
//     ID3DXEffectCompilerImpl_QueryInterface,
//     ID3DXEffectCompilerImpl_AddRef,
//     ID3DXEffectCompilerImpl_Release,
//     /*** ID3DXBaseEffect methods ***/
//     ID3DXEffectCompilerImpl_GetDesc,
//     ID3DXEffectCompilerImpl_GetParameterDesc,
//     ID3DXEffectCompilerImpl_GetTechniqueDesc,
//     ID3DXEffectCompilerImpl_GetPassDesc,
//     ID3DXEffectCompilerImpl_GetFunctionDesc,
//     ID3DXEffectCompilerImpl_GetParameter,
//     ID3DXEffectCompilerImpl_GetParameterByName,
//     ID3DXEffectCompilerImpl_GetParameterBySemantic,
//     ID3DXEffectCompilerImpl_GetParameterElement,
//     ID3DXEffectCompilerImpl_GetTechnique,
//     ID3DXEffectCompilerImpl_GetTechniqueByName,
//     ID3DXEffectCompilerImpl_GetPass,
//     ID3DXEffectCompilerImpl_GetPassByName,
//     ID3DXEffectCompilerImpl_GetFunction,
//     ID3DXEffectCompilerImpl_GetFunctionByName,
//     ID3DXEffectCompilerImpl_GetAnnotation,
//     ID3DXEffectCompilerImpl_GetAnnotationByName,
//     ID3DXEffectCompilerImpl_SetValue,
//     ID3DXEffectCompilerImpl_GetValue,
//     ID3DXEffectCompilerImpl_SetBool,
//     ID3DXEffectCompilerImpl_GetBool,
//     ID3DXEffectCompilerImpl_SetBoolArray,
//     ID3DXEffectCompilerImpl_GetBoolArray,
//     ID3DXEffectCompilerImpl_SetInt,
//     ID3DXEffectCompilerImpl_GetInt,
//     ID3DXEffectCompilerImpl_SetIntArray,
//     ID3DXEffectCompilerImpl_GetIntArray,
//     ID3DXEffectCompilerImpl_SetFloat,
//     ID3DXEffectCompilerImpl_GetFloat,
//     ID3DXEffectCompilerImpl_SetFloatArray,
//     ID3DXEffectCompilerImpl_GetFloatArray,
//     ID3DXEffectCompilerImpl_SetVector,
//     ID3DXEffectCompilerImpl_GetVector,
//     ID3DXEffectCompilerImpl_SetVectorArray,
//     ID3DXEffectCompilerImpl_GetVectorArray,
//     ID3DXEffectCompilerImpl_SetMatrix,
//     ID3DXEffectCompilerImpl_GetMatrix,
//     ID3DXEffectCompilerImpl_SetMatrixArray,
//     ID3DXEffectCompilerImpl_GetMatrixArray,
//     ID3DXEffectCompilerImpl_SetMatrixPointerArray,
//     ID3DXEffectCompilerImpl_GetMatrixPointerArray,
//     ID3DXEffectCompilerImpl_SetMatrixTranspose,
//     ID3DXEffectCompilerImpl_GetMatrixTranspose,
//     ID3DXEffectCompilerImpl_SetMatrixTransposeArray,
//     ID3DXEffectCompilerImpl_GetMatrixTransposeArray,
//     ID3DXEffectCompilerImpl_SetMatrixTransposePointerArray,
//     ID3DXEffectCompilerImpl_GetMatrixTransposePointerArray,
//     ID3DXEffectCompilerImpl_SetString,
//     ID3DXEffectCompilerImpl_GetString,
//     ID3DXEffectCompilerImpl_SetTexture,
//     ID3DXEffectCompilerImpl_GetTexture,
//     ID3DXEffectCompilerImpl_GetPixelShader,
//     ID3DXEffectCompilerImpl_GetVertexShader,
//     ID3DXEffectCompilerImpl_SetArrayRange,
//     /*** ID3DXEffectCompiler methods ***/
//     ID3DXEffectCompilerImpl_SetLiteral,
//     ID3DXEffectCompilerImpl_GetLiteral,
//     ID3DXEffectCompilerImpl_CompileEffect,
//     ID3DXEffectCompilerImpl_CompileShader,
// };
//
// static HRESULT d3dx_parse_sampler(struct d3dx_effect *effect, struct d3dx_sampler *sampler,
//         const char *data, const char **ptr)
// {
//     HRESULT hr;
//     UINT i;
//
//     sampler->state_count = read_u32(ptr);
//     TRACE("Count: %u\n", sampler->state_count);
//
//     sampler->states = calloc(sampler->state_count, sizeof(*sampler->states));
//     if (!sampler->states)
//     {
//         ERR("Out of memory\n");
//         return E_OUTOFMEMORY;
//     }
//
//     for (i = 0; i < sampler->state_count; ++i)
//     {
//         hr = d3dx_parse_state(effect, &sampler->states[i], data, ptr);
//         if (hr != D3D_OK)
//         {
//             WARN("Failed to parse state %u\n", i);
//             goto err_out;
//         }
//     }
//
//     return D3D_OK;
//
// err_out:
//
//     for (i = 0; i < sampler->state_count; ++i)
//     {
//         free_state(&sampler->states[i]);
//     }
//     free(sampler->states);
//     sampler->states = NULL;
//
//     return hr;
// }
//
// static HRESULT d3dx_parse_value(struct d3dx_effect *effect, struct d3dx_parameter *param,
//         void *value, const char *data, const char **ptr)
// {
//     unsigned int i;
//     HRESULT hr;
//     UINT old_size = 0;
//
//     if (param->element_count)
//     {
//         param->data = value;
//
//         for (i = 0; i < param->element_count; ++i)
//         {
//             struct d3dx_parameter *member = &param->members[i];
//
//             hr = d3dx_parse_value(effect, member, value ? (char *)value + old_size : NULL, data, ptr);
//             if (hr != D3D_OK)
//             {
//                 WARN("Failed to parse value %u\n", i);
//                 return hr;
//             }
//
//             old_size += member->bytes;
//         }
//
//         return D3D_OK;
//     }
//
//     switch(param->class)
//     {
//         case D3DXPC_SCALAR:
//         case D3DXPC_VECTOR:
//         case D3DXPC_MATRIX_ROWS:
//         case D3DXPC_MATRIX_COLUMNS:
//             param->data = value;
//             break;
//
//         case D3DXPC_STRUCT:
//             param->data = value;
//
//             for (i = 0; i < param->member_count; ++i)
//             {
//                 struct d3dx_parameter *member = &param->members[i];
//
//                 hr = d3dx_parse_value(effect, member, (char *)value + old_size, data, ptr);
//                 if (hr != D3D_OK)
//                 {
//                     WARN("Failed to parse value %u\n", i);
//                     return hr;
//                 }
//
//                 old_size += member->bytes;
//             }
//             break;
//
//         case D3DXPC_OBJECT:
//             switch (param->type)
//             {
//                 case D3DXPT_STRING:
//                 case D3DXPT_TEXTURE:
//                 case D3DXPT_TEXTURE1D:
//                 case D3DXPT_TEXTURE2D:
//                 case D3DXPT_TEXTURE3D:
//                 case D3DXPT_TEXTURECUBE:
//                 case D3DXPT_PIXELSHADER:
//                 case D3DXPT_VERTEXSHADER:
//                     param->object_id = read_u32(ptr);
//                     TRACE("Id: %u\n", param->object_id);
//                     if (param->object_id >= effect->object_count)
//                     {
//                         WARN("Object index out of bounds: index %u >= object count %u.\n",
//                                 param->object_id, effect->object_count);
//                         return D3DXERR_INVALIDDATA;
//                     }
//                     effect->objects[param->object_id].param = param;
//                     param->data = value;
//                     break;
//
//                 case D3DXPT_SAMPLER:
//                 case D3DXPT_SAMPLER1D:
//                 case D3DXPT_SAMPLER2D:
//                 case D3DXPT_SAMPLER3D:
//                 case D3DXPT_SAMPLERCUBE:
//                 {
//                     struct d3dx_sampler *sampler;
//
//                     sampler = calloc(1, sizeof(*sampler));
//                     if (!sampler)
//                         return E_OUTOFMEMORY;
//
//                     hr = d3dx_parse_sampler(effect, sampler, data, ptr);
//                     if (hr != D3D_OK)
//                     {
//                         free(sampler);
//                         WARN("Failed to parse sampler\n");
//                         return hr;
//                     }
//
//                     param->data = sampler;
//                     break;
//                 }
//
//                 default:
//                     FIXME("Unhandled type %s\n", debug_d3dxparameter_type(param->type));
//                     break;
//             }
//             break;
//
//         default:
//             FIXME("Unhandled class %s\n", debug_d3dxparameter_class(param->class));
//             break;
//     }
//
//     return D3D_OK;
// }
//
// static HRESULT d3dx_parse_init_value(struct d3dx_effect *effect, struct d3dx_parameter *param,
//         const char *data, const char *ptr)
// {
//     UINT size = param->bytes;
//     HRESULT hr;
//     void *value = NULL;
//
//     TRACE("param size: %u\n", size);
//
//     if (size)
//     {
//         value = calloc(1, size);
//         if (!value)
//         {
//             ERR("Failed to allocate data memory.\n");
//             return E_OUTOFMEMORY;
//         }
//
//         switch(param->class)
//         {
//             case D3DXPC_OBJECT:
//                 break;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_VECTOR:
//             case D3DXPC_MATRIX_ROWS:
//             case D3DXPC_MATRIX_COLUMNS:
//             case D3DXPC_STRUCT:
//                 TRACE("Data: %s.\n", debugstr_an(ptr, size));
//                 memcpy(value, ptr, size);
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//
//     hr = d3dx_parse_value(effect, param, value, data, &ptr);
//     if (hr != D3D_OK)
//     {
//         WARN("Failed to parse value\n");
//         free(value);
//         return hr;
//     }
//
//     return D3D_OK;
// }
//
// static HRESULT d3dx9_parse_name(char **name, const char *ptr)
// {
//     unsigned int size;
//
//     size = read_u32(&ptr);
//     TRACE("Name size: %#x.\n", size);
//
//     if (!size)
//     {
//         return D3D_OK;
//     }
//
//     *name = malloc(size);
//     if (!*name)
//     {
//         ERR("Failed to allocate name memory.\n");
//         return E_OUTOFMEMORY;
//     }
//
//     TRACE("Name: %s.\n", debugstr_an(ptr, size));
//     memcpy(*name, ptr, size);
//
//     return D3D_OK;
// }
//
// static HRESULT d3dx9_copy_data(struct d3dx_effect *effect, unsigned int object_id, const char **ptr)
// {
//     struct d3dx_object *object = &effect->objects[object_id];
//
//     if (object->size || object->data)
//     {
//         if (object_id)
//             FIXME("Overwriting object id %u!\n", object_id);
//         else
//             TRACE("Overwriting object id 0.\n");
//
//         free(object->data);
//         object->data = NULL;
//     }
//
//     object->size = read_u32(ptr);
//     TRACE("Data size: %#x.\n", object->size);
//
//     if (!object->size)
//         return D3D_OK;
//
//     object->data = malloc(object->size);
//     if (!object->data)
//     {
//         ERR("Failed to allocate object memory.\n");
//         return E_OUTOFMEMORY;
//     }
//
//     TRACE("Data: %s.\n", debugstr_an(*ptr, object->size));
//     memcpy(object->data, *ptr, object->size);
//
//     *ptr += ((object->size + 3) & ~3);
//
//     return D3D_OK;
// }
//
// static void param_set_magic_number(struct d3dx_parameter *param)
// {
//     memcpy(param->magic_string, parameter_magic_string, sizeof(parameter_magic_string));
// }
//
// static void add_param_to_tree(struct d3dx_effect *effect, struct d3dx_parameter *param,
//         struct d3dx_parameter *parent, char separator, unsigned int element)
// {
//     const char *parent_name = parent ? parent->full_name : NULL;
//     unsigned int i;
//
//     TRACE("Adding parameter %p (%s - parent %p, element %u) to the rbtree.\n",
//             param, debugstr_a(param->name), parent, element);
//
//     if (parent_name)
//     {
//         unsigned int parent_name_len = strlen(parent_name);
//         unsigned int name_len = strlen(param->name);
//         unsigned int part_str_len;
//         unsigned int len;
//         char part_str[16];
//
//         if (separator == '[')
//         {
//             sprintf(part_str, "[%u]", element);
//             part_str_len = strlen(part_str);
//             name_len = 0;
//         }
//         else
//         {
//             part_str[0] = separator;
//             part_str[1] = 0;
//             part_str_len = 1;
//         }
//         len = parent_name_len + part_str_len + name_len + 1;
//
//         if (!(param->full_name = malloc(len)))
//         {
//             ERR("Out of memory.\n");
//             return;
//         }
//
//         memcpy(param->full_name, parent_name, parent_name_len);
//         memcpy(param->full_name + parent_name_len, part_str, part_str_len);
//         memcpy(param->full_name + parent_name_len + part_str_len, param->name, name_len);
//         param->full_name[len - 1] = 0;
//     }
//     else
//     {
//         if (!(param->full_name = strdup(param->name)))
//         {
//             ERR("Out of memory.\n");
//             return;
//         }
//     }
//     TRACE("Full name is %s.\n", param->full_name);
//     wine_rb_put(&effect->params.tree, param->full_name, &param->rb_entry);
//
//     if (is_top_level_parameter(param))
//         for (i = 0; i < param->top_level_param->annotation_count; ++i)
//             add_param_to_tree(effect, &param->top_level_param->annotations[i], param, '@', 0);
//
//     if (param->element_count)
//         for (i = 0; i < param->element_count; ++i)
//             add_param_to_tree(effect, &param->members[i], param, '[', i);
//     else
//         for (i = 0; i < param->member_count; ++i)
//             add_param_to_tree(effect, &param->members[i], param, '.', 0);
// }
//
// static HRESULT d3dx_parse_effect_typedef(struct d3dx_effect *effect, struct d3dx_parameter *param,
// 	const char *data, const char **ptr, struct d3dx_parameter *parent, UINT flags)
// {
//     uint32_t offset;
//     HRESULT hr;
//     UINT i;
//
//     param->flags = flags;
//
//     if (!parent)
//     {
//         param->type = read_u32(ptr);
//         TRACE("Type: %s.\n", debug_d3dxparameter_type(param->type));
//
//         param->class = read_u32(ptr);
//         TRACE("Class: %s.\n", debug_d3dxparameter_class(param->class));
//
//         offset = read_u32(ptr);
//         TRACE("Type name offset: %#x.\n", offset);
//         hr = d3dx9_parse_name(&param->name, data + offset);
//         if (hr != D3D_OK)
//         {
//             WARN("Failed to parse name\n");
//             goto err_out;
//         }
//
//         offset = read_u32(ptr);
//         TRACE("Type semantic offset: %#x.\n", offset);
//         hr = d3dx9_parse_name(&param->semantic, data + offset);
//         if (hr != D3D_OK)
//         {
//             WARN("Failed to parse semantic\n");
//             goto err_out;
//         }
//
//         param->element_count = read_u32(ptr);
//         TRACE("Elements: %u.\n", param->element_count);
//
//         switch (param->class)
//         {
//             case D3DXPC_VECTOR:
//                 param->columns = read_u32(ptr);
//                 TRACE("Columns: %u.\n", param->columns);
//
//                 param->rows = read_u32(ptr);
//                 TRACE("Rows: %u.\n", param->rows);
//
//                 /* sizeof(DWORD) * rows * columns */
//                 param->bytes = 4 * param->rows * param->columns;
//                 break;
//
//             case D3DXPC_SCALAR:
//             case D3DXPC_MATRIX_ROWS:
//             case D3DXPC_MATRIX_COLUMNS:
//                 param->rows = read_u32(ptr);
//                 TRACE("Rows: %u.\n", param->rows);
//
//                 param->columns = read_u32(ptr);
//                 TRACE("Columns: %u.\n", param->columns);
//
//                 /* sizeof(DWORD) * rows * columns */
//                 param->bytes = 4 * param->rows * param->columns;
//                 break;
//
//             case D3DXPC_STRUCT:
//                 param->member_count = read_u32(ptr);
//                 TRACE("Members: %u.\n", param->member_count);
//                 break;
//
//             case D3DXPC_OBJECT:
//                 switch (param->type)
//                 {
//                     case D3DXPT_STRING:
//                     case D3DXPT_PIXELSHADER:
//                     case D3DXPT_VERTEXSHADER:
//                     case D3DXPT_TEXTURE:
//                     case D3DXPT_TEXTURE1D:
//                     case D3DXPT_TEXTURE2D:
//                     case D3DXPT_TEXTURE3D:
//                     case D3DXPT_TEXTURECUBE:
//                         param->bytes = sizeof(void *);
//                         break;
//
//                     case D3DXPT_SAMPLER:
//                     case D3DXPT_SAMPLER1D:
//                     case D3DXPT_SAMPLER2D:
//                     case D3DXPT_SAMPLER3D:
//                     case D3DXPT_SAMPLERCUBE:
//                         param->bytes = 0;
//                         break;
//
//                     default:
//                         FIXME("Unhandled type %s.\n", debug_d3dxparameter_type(param->type));
//                         break;
//                 }
//                 break;
//
//             default:
//                 FIXME("Unhandled class %s.\n", debug_d3dxparameter_class(param->class));
//                 break;
//         }
//     }
//     else
//     {
//         /* elements */
//         param->type = parent->type;
//         param->class = parent->class;
//         param->name = parent->name;
//         param->semantic = parent->semantic;
//         param->element_count = 0;
//         param->member_count = parent->member_count;
//         param->bytes = parent->bytes;
//         param->rows = parent->rows;
//         param->columns = parent->columns;
//     }
//
//     if (param->element_count)
//     {
//         unsigned int param_bytes = 0;
//         const char *save_ptr = *ptr;
//
//         param->members = calloc(param->element_count, sizeof(*param->members));
//         if (!param->members)
//         {
//             ERR("Out of memory\n");
//             hr = E_OUTOFMEMORY;
//             goto err_out;
//         }
//
//         for (i = 0; i < param->element_count; ++i)
//         {
//             *ptr = save_ptr;
//
//             param_set_magic_number(&param->members[i]);
//             hr = d3dx_parse_effect_typedef(effect, &param->members[i], data, ptr, param, flags);
//             if (hr != D3D_OK)
//             {
//                 WARN("Failed to parse member %u\n", i);
//                 goto err_out;
//             }
//
//             param_bytes += param->members[i].bytes;
//         }
//
//         param->bytes = param_bytes;
//     }
//     else if (param->member_count)
//     {
//         param->members = calloc(param->member_count, sizeof(*param->members));
//         if (!param->members)
//         {
//             ERR("Out of memory\n");
//             hr = E_OUTOFMEMORY;
//             goto err_out;
//         }
//
//         for (i = 0; i < param->member_count; ++i)
//         {
//             param_set_magic_number(&param->members[i]);
//             hr = d3dx_parse_effect_typedef(effect, &param->members[i], data, ptr, NULL, flags);
//             if (hr != D3D_OK)
//             {
//                 WARN("Failed to parse member %u\n", i);
//                 goto err_out;
//             }
//
//             param->bytes += param->members[i].bytes;
//         }
//     }
//     return D3D_OK;
//
// err_out:
//
//     if (param->members)
//     {
//         unsigned int count = param->element_count ? param->element_count : param->member_count;
//
//         for (i = 0; i < count; ++i)
//             free_parameter(&param->members[i], param->element_count != 0, TRUE);
//         free(param->members);
//         param->members = NULL;
//     }
//
//     if (!parent)
//     {
//         free(param->name);
//         free(param->semantic);
//     }
//     param->name = NULL;
//     param->semantic = NULL;
//
//     return hr;
// }
//
// static HRESULT d3dx_parse_effect_annotation(struct d3dx_effect *effect, struct d3dx_parameter *anno,
//         const char *data, const char **ptr)
// {
//     const char *ptr2;
//     uint32_t offset;
//     HRESULT hr;
//
//     anno->flags = D3DX_PARAMETER_ANNOTATION;
//
//     offset = read_u32(ptr);
//     TRACE("Typedef offset: %#x.\n", offset);
//     ptr2 = data + offset;
//     hr = d3dx_parse_effect_typedef(effect, anno, data, &ptr2, NULL, D3DX_PARAMETER_ANNOTATION);
//     if (hr != D3D_OK)
//     {
//         WARN("Failed to parse type definition.\n");
//         return hr;
//     }
//
//     offset = read_u32(ptr);
//     TRACE("Value offset: %#x.\n", offset);
//     hr = d3dx_parse_init_value(effect, anno, data, data + offset);
//     if (hr != D3D_OK)
//     {
//         WARN("Failed to parse value.\n");
//         return hr;
//     }
//
//     return D3D_OK;
// }
//
// static HRESULT d3dx_parse_state(struct d3dx_effect *effect, struct d3dx_state *state,
//         const char *data, const char **ptr)
// {
//     struct d3dx_parameter *param = &state->parameter;
//     enum STATE_CLASS state_class;
//     const char *ptr2;
//     uint32_t offset;
//     void *new_data;
//     HRESULT hr;
//
//     state->type = ST_CONSTANT;
//
//     state->operation = read_u32(ptr);
//     if (state->operation >= ARRAY_SIZE(state_table))
//     {
//         WARN("Unknown state operation %u.\n", state->operation);
//         return D3DERR_INVALIDCALL;
//     }
//     TRACE("Operation: %#x (%s).\n", state->operation, state_table[state->operation].name);
//
//     state->index = read_u32(ptr);
//     TRACE("Index: %#x.\n", state->index);
//
//     offset = read_u32(ptr);
//     TRACE("Typedef offset: %#x.\n", offset);
//     ptr2 = data + offset;
//     hr = d3dx_parse_effect_typedef(effect, param, data, &ptr2, NULL, 0);
//     if (hr != D3D_OK)
//     {
//         WARN("Failed to parse type definition\n");
//         goto err_out;
//     }
//
//     offset = read_u32(ptr);
//     TRACE("Value offset: %#x.\n", offset);
//     hr = d3dx_parse_init_value(effect, param, data, data + offset);
//     if (hr != D3D_OK)
//     {
//         WARN("Failed to parse value\n");
//         goto err_out;
//     }
//
//     if (((state_class = state_table[state->operation].class) == SC_VERTEXSHADER
//             || state_class == SC_PIXELSHADER || state_class == SC_TEXTURE)
//             && param->bytes < sizeof(void *))
//     {
//         if (param->type != D3DXPT_INT || *(unsigned int *)param->data)
//         {
//             FIXME("Unexpected parameter for object, param->type %#x, param->class %#x, *param->data %#x.\n",
//                     param->type, param->class, *(unsigned int *)param->data);
//             hr = D3DXERR_INVALIDDATA;
//             goto err_out;
//         }
//
//         new_data = realloc(param->data, sizeof(void *));
//         if (!new_data)
//         {
//             ERR("Out of memory.\n");
//             hr = E_OUTOFMEMORY;
//             goto err_out;
//         }
//         memset(new_data, 0, sizeof(void *));
//         param->data = new_data;
//         param->bytes = sizeof(void *);
//     }
//
//     return D3D_OK;
//
// err_out:
//
//     free_parameter(param, FALSE, FALSE);
//
//     return hr;
// }
//
// static HRESULT d3dx_parse_effect_parameter(struct d3dx_effect *effect, struct d3dx_top_level_parameter *param,
//         const char *data, const char **ptr)
// {
//     const char *ptr2;
//     uint32_t offset;
//     unsigned int i;
//     HRESULT hr;
//
//     offset = read_u32(ptr);
//     TRACE("Typedef offset: %#x.\n", offset);
//     ptr2 = data + offset;
//
//     offset = read_u32(ptr);
//     TRACE("Value offset: %#x.\n", offset);
//
//     param->param.flags = read_u32(ptr);
//     TRACE("Flags: %#x.\n", param->param.flags);
//
//     param->annotation_count = read_u32(ptr);
//     TRACE("Annotation count: %u.\n", param->annotation_count);
//
//     hr = d3dx_parse_effect_typedef(effect, &param->param, data, &ptr2, NULL, param->param.flags);
//     if (hr != D3D_OK)
//     {
//         WARN("Failed to parse type definition.\n");
//         return hr;
//     }
//
//     hr = d3dx_parse_init_value(effect, &param->param, data, data + offset);
//     if (hr != D3D_OK)
//     {
//         WARN("Failed to parse value.\n");
//         return hr;
//     }
//
//     if (param->annotation_count)
//     {
//         param->annotations = calloc(param->annotation_count, sizeof(*param->annotations));
//         if (!param->annotations)
//         {
//             ERR("Out of memory.\n");
//             hr = E_OUTOFMEMORY;
//             goto err_out;
//         }
//
//         for (i = 0; i < param->annotation_count; ++i)
//         {
//             param_set_magic_number(&param->annotations[i]);
//             hr = d3dx_parse_effect_annotation(effect, &param->annotations[i], data, ptr);
//             if (hr != D3D_OK)
//             {
//                 WARN("Failed to parse annotation.\n");
//                 goto err_out;
//             }
//         }
//     }
//
//     return D3D_OK;
//
// err_out:
//
//     if (param->annotations)
//     {
//         for (i = 0; i < param->annotation_count; ++i)
//             free_parameter(&param->annotations[i], FALSE, FALSE);
//         free(param->annotations);
//         param->annotations = NULL;
//     }
//
//     return hr;
// }
//
// static HRESULT d3dx_parse_effect_pass(struct d3dx_effect *effect, struct d3dx_pass *pass,
//         const char *data, const char **ptr)
// {
//     struct d3dx_state *states = NULL;
//     char *name = NULL;
//     uint32_t offset;
//     unsigned int i;
//     HRESULT hr;
//
//     offset = read_u32(ptr);
//     TRACE("Pass name offset: %#x.\n", offset);
//     hr = d3dx9_parse_name(&name, data + offset);
//     if (hr != D3D_OK)
//     {
//         WARN("Failed to parse name.\n");
//         goto err_out;
//     }
//
//     pass->annotation_count = read_u32(ptr);
//     TRACE("Annotation count: %u.\n", pass->annotation_count);
//
//     pass->state_count = read_u32(ptr);
//     TRACE("State count: %u.\n", pass->state_count);
//
//     if (pass->annotation_count)
//     {
//         pass->annotations = calloc(pass->annotation_count, sizeof(*pass->annotations));
//         if (!pass->annotations)
//         {
//             ERR("Out of memory\n");
//             hr = E_OUTOFMEMORY;
//             goto err_out;
//         }
//
//         for (i = 0; i < pass->annotation_count; ++i)
//         {
//             param_set_magic_number(&pass->annotations[i]);
//             hr = d3dx_parse_effect_annotation(effect, &pass->annotations[i], data, ptr);
//             if (hr != D3D_OK)
//             {
//                 WARN("Failed to parse annotation %u\n", i);
//                 goto err_out;
//             }
//         }
//     }
//
//     if (pass->state_count)
//     {
//         states = calloc(pass->state_count, sizeof(*states));
//         if (!states)
//         {
//             ERR("Out of memory\n");
//             hr = E_OUTOFMEMORY;
//             goto err_out;
//         }
//
//         for (i = 0; i < pass->state_count; ++i)
//         {
//             hr = d3dx_parse_state(effect, &states[i], data, ptr);
//             if (hr != D3D_OK)
//             {
//                 WARN("Failed to parse annotation %u\n", i);
//                 goto err_out;
//             }
//         }
//     }
//
//     pass->name = name;
//     pass->states = states;
//
//     return D3D_OK;
//
// err_out:
//
//     if (pass->annotations)
//     {
//         for (i = 0; i < pass->annotation_count; ++i)
//             free_parameter(&pass->annotations[i], FALSE, FALSE);
//         free(pass->annotations);
//         pass->annotations = NULL;
//     }
//
//     if (states)
//     {
//         for (i = 0; i < pass->state_count; ++i)
//         {
//             free_state(&states[i]);
//         }
//         free(states);
//     }
//
//     free(name);
//
//     return hr;
// }
//
// static HRESULT d3dx_parse_effect_technique(struct d3dx_effect *effect, struct d3dx_technique *technique,
//         const char *data, const char **ptr)
// {
//     char *name = NULL;
//     uint32_t offset;
//     unsigned int i;
//     HRESULT hr;
//
//     offset = read_u32(ptr);
//     TRACE("Technique name offset: %#x.\n", offset);
//     hr = d3dx9_parse_name(&name, data + offset);
//     if (hr != D3D_OK)
//     {
//         WARN("Failed to parse name\n");
//         goto err_out;
//     }
//
//     technique->annotation_count = read_u32(ptr);
//     TRACE("Annotation count: %u.\n", technique->annotation_count);
//
//     technique->pass_count = read_u32(ptr);
//     TRACE("Pass count: %u.\n", technique->pass_count);
//
//     if (technique->annotation_count)
//     {
//         technique->annotations = calloc(technique->annotation_count, sizeof(*technique->annotations));
//         if (!technique->annotations)
//         {
//             ERR("Out of memory\n");
//             hr = E_OUTOFMEMORY;
//             goto err_out;
//         }
//
//         for (i = 0; i < technique->annotation_count; ++i)
//         {
//             param_set_magic_number(&technique->annotations[i]);
//             hr = d3dx_parse_effect_annotation(effect, &technique->annotations[i], data, ptr);
//             if (hr != D3D_OK)
//             {
//                 WARN("Failed to parse annotation %u\n", i);
//                 goto err_out;
//             }
//         }
//     }
//
//     if (technique->pass_count)
//     {
//         technique->passes = calloc(technique->pass_count, sizeof(*technique->passes));
//         if (!technique->passes)
//         {
//             ERR("Out of memory\n");
//             hr = E_OUTOFMEMORY;
//             goto err_out;
//         }
//
//         for (i = 0; i < technique->pass_count; ++i)
//         {
//             hr = d3dx_parse_effect_pass(effect, &technique->passes[i], data, ptr);
//             if (hr != D3D_OK)
//             {
//                 WARN("Failed to parse pass %u\n", i);
//                 goto err_out;
//             }
//         }
//     }
//
//     technique->name = name;
//
//     return D3D_OK;
//
// err_out:
//
//     if (technique->passes)
//     {
//         for (i = 0; i < technique->pass_count; ++i)
//             free_pass(&technique->passes[i]);
//         free(technique->passes);
//         technique->passes = NULL;
//     }
//
//     if (technique->annotations)
//     {
//         for (i = 0; i < technique->annotation_count; ++i)
//             free_parameter(&technique->annotations[i], FALSE, FALSE);
//         free(technique->annotations);
//         technique->annotations = NULL;
//     }
//
//     free(name);
//
//     return hr;
// }
//
// static HRESULT d3dx9_create_object(struct d3dx_effect *effect, struct d3dx_object *object)
// {
//     struct d3dx_parameter *param = object->param;
//     IDirect3DDevice9 *device = effect->device;
//     HRESULT hr;
//
//     if (*(char **)param->data)
//         ERR("Parameter data already allocated.\n");
//
//     switch (param->type)
//     {
//         case D3DXPT_STRING:
//             *(char **)param->data = malloc(object->size);
//             if (!*(char **)param->data)
//             {
//                 ERR("Out of memory.\n");
//                 return E_OUTOFMEMORY;
//             }
//             memcpy(*(char **)param->data, object->data, object->size);
//             break;
//         case D3DXPT_VERTEXSHADER:
//             if (FAILED(hr = IDirect3DDevice9_CreateVertexShader(device, object->data,
//                     (IDirect3DVertexShader9 **)param->data)))
//             {
//                 WARN("Failed to create vertex shader.\n");
//                 object->creation_failed = TRUE;
//             }
//             break;
//         case D3DXPT_PIXELSHADER:
//             if (FAILED(hr = IDirect3DDevice9_CreatePixelShader(device, object->data,
//                     (IDirect3DPixelShader9 **)param->data)))
//             {
//                 WARN("Failed to create pixel shader.\n");
//                 object->creation_failed = TRUE;
//             }
//             break;
//         default:
//             break;
//     }
//     return D3D_OK;
// }
//
// static HRESULT d3dx_parse_array_selector(struct d3dx_effect *effect, struct d3dx_state *state,
//         const char **skip_constants, unsigned int skip_constants_count)
// {
//     struct d3dx_parameter *param = &state->parameter;
//     struct d3dx_object *object = &effect->objects[param->object_id];
//     char *ptr = object->data;
//     uint32_t string_size;
//     HRESULT ret;
//
//     TRACE("Parsing array entry selection state for parameter %p.\n", param);
//
//     string_size = *(uint32_t *)ptr;
//     state->referenced_param = get_parameter_by_name(&effect->params, NULL, ptr + 4);
//     if (state->referenced_param)
//     {
//         TRACE("Mapping to parameter %s.\n", debugstr_a(state->referenced_param->name));
//     }
//     else
//     {
//         FIXME("Referenced parameter %s not found.\n", ptr + 4);
//         return D3DXERR_INVALIDDATA;
//     }
//
//     if (string_size % sizeof(uint32_t))
//         FIXME("Unaligned string_size %u.\n", string_size);
//     if (FAILED(ret = d3dx_create_param_eval(&effect->params, (uint32_t *)(ptr + string_size) + 1,
//             object->size - (string_size + sizeof(uint32_t)), D3DXPT_INT, &param->param_eval,
//             get_version_counter_ptr(effect), NULL, 0)))
//         return ret;
//     ret = D3D_OK;
//     param = state->referenced_param;
//     if (param->type == D3DXPT_VERTEXSHADER || param->type == D3DXPT_PIXELSHADER)
//     {
//         unsigned int i;
//
//         for (i = 0; i < param->element_count; i++)
//         {
//             if (param->members[i].type != param->type)
//             {
//                 FIXME("Unexpected member parameter type %u, expected %u.\n", param->members[i].type, param->type);
//                 return D3DXERR_INVALIDDATA;
//             }
//             if (!param->members[i].param_eval)
//             {
//                 TRACE("Creating preshader for object %u.\n", param->members[i].object_id);
//                 object = &effect->objects[param->members[i].object_id];
//                 if (FAILED(ret = d3dx_create_param_eval(&effect->params, object->data, object->size, param->type,
//                         &param->members[i].param_eval, get_version_counter_ptr(effect),
//                         skip_constants, skip_constants_count)))
//                     break;
//             }
//         }
//     }
//     return ret;
// }
//
// static HRESULT d3dx_parse_resource(struct d3dx_effect *effect, const char *data, const char **ptr,
//         const char **skip_constants, unsigned int skip_constants_count)
// {
//     unsigned int index, state_index, usage, element_index, technique_index;
//     struct d3dx_parameter *param;
//     struct d3dx_object *object;
//     struct d3dx_state *state;
//     HRESULT hr = E_FAIL;
//
//     technique_index = read_u32(ptr);
//     TRACE("technique_index: %u.\n", technique_index);
//
//     index = read_u32(ptr);
//     TRACE("index: %u.\n", index);
//
//     element_index = read_u32(ptr);
//     TRACE("element_index: %u.\n", element_index);
//
//     state_index = read_u32(ptr);
//     TRACE("state_index: %u.\n", state_index);
//
//     usage = read_u32(ptr);
//     TRACE("usage: %u.\n", usage);
//
//     if (technique_index == 0xffffffff)
//     {
//         struct d3dx_parameter *parameter;
//         struct d3dx_sampler *sampler;
//
//         if (index >= effect->params.count)
//         {
//             WARN("Index out of bounds: index %u >= parameter count %u.\n", index, effect->params.count);
//             return E_FAIL;
//         }
//
//         parameter = &effect->params.parameters[index].param;
//         if (element_index != 0xffffffff)
//         {
//             if (element_index >= parameter->element_count && parameter->element_count != 0)
//             {
//                 WARN("Index out of bounds: element_index %u >= element_count %u.\n", element_index, parameter->element_count);
//                 return E_FAIL;
//             }
//
//             if (parameter->element_count)
//                 parameter = &parameter->members[element_index];
//         }
//
//         sampler = parameter->data;
//         if (state_index >= sampler->state_count)
//         {
//             WARN("Index out of bounds: state_index %u >= state_count %u.\n", state_index, sampler->state_count);
//             return E_FAIL;
//         }
//
//         state = &sampler->states[state_index];
//     }
//     else
//     {
//         struct d3dx_technique *technique;
//         struct d3dx_pass *pass;
//
//         if (technique_index >= effect->technique_count)
//         {
//             WARN("Index out of bounds: technique_index %u >= technique_count %u.\n", technique_index,
//                   effect->technique_count);
//             return E_FAIL;
//         }
//
//         technique = &effect->techniques[technique_index];
//         if (index >= technique->pass_count)
//         {
//             WARN("Index out of bounds: index %u >= pass_count %u.\n", index, technique->pass_count);
//             return E_FAIL;
//         }
//
//         pass = &technique->passes[index];
//         if (state_index >= pass->state_count)
//         {
//             WARN("Index out of bounds: state_index %u >= state_count %u.\n", state_index, pass->state_count);
//             return E_FAIL;
//         }
//
//         state = &pass->states[state_index];
//     }
//
//     TRACE("State operation %#x (%s).\n", state->operation, state_table[state->operation].name);
//     param = &state->parameter;
//     TRACE("Using object id %u.\n", param->object_id);
//     object = &effect->objects[param->object_id];
//
//     TRACE("Usage %u: class %s, type %s.\n", usage, debug_d3dxparameter_class(param->class),
//             debug_d3dxparameter_type(param->type));
//     switch (usage)
//     {
//         case 0:
//             switch (param->type)
//             {
//                 case D3DXPT_VERTEXSHADER:
//                 case D3DXPT_PIXELSHADER:
//                     state->type = ST_CONSTANT;
//                     if (FAILED(hr = d3dx9_copy_data(effect, param->object_id, ptr)))
//                         return hr;
//
//                     if (object->data)
//                     {
//                         if (FAILED(hr = d3dx9_create_object(effect, object)))
//                             return hr;
//                         if (FAILED(hr = d3dx_create_param_eval(&effect->params, object->data, object->size, param->type,
//                                 &param->param_eval, get_version_counter_ptr(effect),
//                                 skip_constants, skip_constants_count)))
//                             return hr;
//                     }
//                     break;
//
//                 case D3DXPT_BOOL:
//                 case D3DXPT_INT:
//                 case D3DXPT_FLOAT:
//                 case D3DXPT_STRING:
//                     state->type = ST_FXLC;
//                     if (FAILED(hr = d3dx9_copy_data(effect, param->object_id, ptr)))
//                         return hr;
//                     if (FAILED(hr = d3dx_create_param_eval(&effect->params, object->data, object->size, param->type,
//                             &param->param_eval, get_version_counter_ptr(effect), NULL, 0)))
//                         return hr;
//                     break;
//
//                 default:
//                     FIXME("Unhandled type %s\n", debug_d3dxparameter_type(param->type));
//                     break;
//             }
//             break;
//
//         case 1:
//             state->type = ST_PARAMETER;
//             if (FAILED(hr = d3dx9_copy_data(effect, param->object_id, ptr)))
//                 return hr;
//
//             TRACE("Looking for parameter %s.\n", debugstr_a(object->data));
//             state->referenced_param = get_parameter_by_name(&effect->params, NULL, object->data);
//             if (state->referenced_param)
//             {
//                 struct d3dx_parameter *refpar = state->referenced_param;
//
//                 TRACE("Mapping to parameter %p, having object id %u.\n", refpar, refpar->object_id);
//                 if (refpar->type == D3DXPT_VERTEXSHADER || refpar->type == D3DXPT_PIXELSHADER)
//                 {
//                     struct d3dx_object *refobj = &effect->objects[refpar->object_id];
//
//                     if (!refpar->param_eval)
//                     {
//                         if (FAILED(hr = d3dx_create_param_eval(&effect->params, refobj->data, refobj->size,
//                                 refpar->type, &refpar->param_eval, get_version_counter_ptr(effect),
//                                 skip_constants, skip_constants_count)))
//                             return hr;
//                     }
//                 }
//             }
//             else
//             {
//                 FIXME("Referenced parameter %s not found.\n", (char *)object->data);
//                 return D3DXERR_INVALIDDATA;
//             }
//             break;
//
//         case 2:
//             state->type = ST_ARRAY_SELECTOR;
//             if (FAILED(hr = d3dx9_copy_data(effect, param->object_id, ptr)))
//                 return hr;
//             hr = d3dx_parse_array_selector(effect, state, skip_constants, skip_constants_count);
//             break;
//
//         default:
//             FIXME("Unknown usage %u.\n", usage);
//             break;
//     }
//
//     return hr;
// }
//
// static BOOL param_set_top_level_param(void *top_level_param, struct d3dx_parameter *param)
// {
//     param->top_level_param = top_level_param;
//     return FALSE;
// }
//
// static HRESULT d3dx_parse_effect(struct d3dx_effect *effect, const char *data, UINT data_size,
//         uint32_t start, const char **skip_constants, unsigned int skip_constants_count)
// {
//     unsigned int string_count, resource_count, params_count, shader_count;
//     const char *ptr = data + start;
//     unsigned int i;
//     HRESULT hr;
//
//     params_count = read_u32(&ptr);
//     TRACE("Parameter count: %u.\n", params_count);
//
//     effect->technique_count = read_u32(&ptr);
//     TRACE("Technique count: %u.\n", effect->technique_count);
//
//     /* This value appears to be equal to a number of shader variables, with each pass contributing
//        one additional slot. */
//     shader_count = read_u32(&ptr);
//     TRACE("Shader count: %u.\n", shader_count);
//
//     effect->object_count = read_u32(&ptr);
//     TRACE("Object count: %u.\n", effect->object_count);
//
//     effect->objects = calloc(effect->object_count, sizeof(*effect->objects));
//     if (!effect->objects)
//     {
//         ERR("Out of memory.\n");
//         hr = E_OUTOFMEMORY;
//         goto err_out;
//     }
//
//     if (FAILED(hr = d3dx_init_parameters_store(&effect->params, params_count)))
//     {
//         hr = E_OUTOFMEMORY;
//         goto err_out;
//     }
//
//     for (i = 0; i < effect->params.count; ++i)
//     {
//         param_set_magic_number(&effect->params.parameters[i].param);
//         hr = d3dx_parse_effect_parameter(effect, &effect->params.parameters[i], data, &ptr);
//         if (hr != D3D_OK)
//         {
//             WARN("Failed to parse parameter %u.\n", i);
//             goto err_out;
//         }
//         walk_parameter_tree(&effect->params.parameters[i].param, param_set_top_level_param, &effect->params.parameters[i]);
//         add_param_to_tree(effect, &effect->params.parameters[i].param, NULL, 0, 0);
//     }
//
//     if (effect->technique_count)
//     {
//         effect->techniques = calloc(effect->technique_count, sizeof(*effect->techniques));
//         if (!effect->techniques)
//         {
//             ERR("Out of memory.\n");
//             hr = E_OUTOFMEMORY;
//             goto err_out;
//         }
//
//         for (i = 0; i < effect->technique_count; ++i)
//         {
//             TRACE("Parsing technique %u.\n", i);
//             hr = d3dx_parse_effect_technique(effect, &effect->techniques[i], data, &ptr);
//             if (hr != D3D_OK)
//             {
//                 WARN("Failed to parse technique %u.\n", i);
//                 goto err_out;
//             }
//         }
//     }
//
//     string_count = read_u32(&ptr);
//     TRACE("String count: %u.\n", string_count);
//
//     resource_count = read_u32(&ptr);
//     TRACE("Resource count: %u.\n", resource_count);
//
//     for (i = 0; i < string_count; ++i)
//     {
//         unsigned int id;
//
//         id = read_u32(&ptr);
//         TRACE("id: %u.\n", id);
//
//         if (FAILED(hr = d3dx9_copy_data(effect, id, &ptr)))
//             goto err_out;
//
//         if (effect->objects[id].data)
//         {
//             if (FAILED(hr = d3dx9_create_object(effect, &effect->objects[id])))
//                 goto err_out;
//         }
//     }
//
//     for (i = 0; i < resource_count; ++i)
//     {
//         TRACE("parse resource %u.\n", i);
//
//         hr = d3dx_parse_resource(effect, data, &ptr, skip_constants, skip_constants_count);
//         if (hr != D3D_OK)
//         {
//             WARN("Failed to parse resource %u.\n", i);
//             goto err_out;
//         }
//     }
//
//     for (i = 0; i < effect->params.count; ++i)
//     {
//         if (FAILED(hr = d3dx_pool_sync_shared_parameter(effect->pool, &effect->params.parameters[i])))
//             goto err_out;
//         effect->params.parameters[i].version_counter = get_version_counter_ptr(effect);
//         set_dirty(&effect->params.parameters[i].param);
//     }
//     return D3D_OK;
//
// err_out:
//
//     if (effect->techniques)
//     {
//         for (i = 0; i < effect->technique_count; ++i)
//             free_technique(&effect->techniques[i]);
//         free(effect->techniques);
//         effect->techniques = NULL;
//     }
//
//     d3dx_parameters_store_cleanup(&effect->params);
//
//     if (effect->objects)
//     {
//         for (i = 0; i < effect->object_count; ++i)
//         {
//             free_object(&effect->objects[i]);
//         }
//         free(effect->objects);
//         effect->objects = NULL;
//     }
//
//     return hr;
// }
//
// #define INITIAL_CONST_NAMES_SIZE 4
//
// static char *next_valid_constant_name(char **string)
// {
//     char *ret = *string;
//     char *next;
//
//     while (*ret && !isalpha(*ret) && *ret != '_')
//         ++ret;
//     if (!*ret)
//         return NULL;
//
//     next = ret + 1;
//     while (isalpha(*next) || isdigit(*next) || *next == '_')
//         ++next;
//     if (*next)
//         *next++ = 0;
//     *string = next;
//     return ret;
// }
//
// static const char **parse_skip_constants_string(char *skip_constants_string, unsigned int *names_count)
// {
//     const char **names, **new_alloc;
//     const char *name;
//     char *s;
//     unsigned int size = INITIAL_CONST_NAMES_SIZE;
//
//     names = malloc(sizeof(*names) * size);
//     if (!names)
//         return NULL;
//
//     *names_count = 0;
//     s = skip_constants_string;
//     while ((name = next_valid_constant_name(&s)))
//     {
//         if (*names_count == size)
//         {
//             size *= 2;
//             new_alloc = realloc(names, sizeof(*names) * size);
//             if (!new_alloc)
//             {
//                 free(names);
//                 return NULL;
//             }
//             names = new_alloc;
//         }
//         names[(*names_count)++] = name;
//     }
//     new_alloc = realloc(names, *names_count * sizeof(*names));
//     if (!new_alloc)
//         return names;
//     return new_alloc;
// }
//
// static HRESULT d3dx9_effect_init_from_binary(struct d3dx_effect *effect,
//         struct IDirect3DDevice9 *device, const char *data, SIZE_T data_size,
//         unsigned int flags, struct ID3DXEffectPool *pool, const char *skip_constants_string)
// {
//     unsigned int skip_constants_count = 0;
//     char *skip_constants_buffer = NULL;
//     const char **skip_constants = NULL;
//     const char *ptr = data;
//     uint32_t tag, offset;
//     unsigned int i, j;
//     HRESULT hr;
//
//     effect->ID3DXEffect_iface.lpVtbl = &ID3DXEffect_Vtbl;
//     effect->ref = 1;
//
//     effect->flags = flags;
//
//     list_init(&effect->parameter_block_list);
//
//     tag = read_u32(&ptr);
//     TRACE("Tag: %#x.\n", tag);
//
//     if (!(flags & D3DXFX_NOT_CLONEABLE))
//     {
//         if (!(effect->source = malloc(data_size)))
//             return E_OUTOFMEMORY;
//         memcpy(effect->source, data, data_size);
//         effect->source_size = data_size;
//     }
//
//     if (pool)
//     {
//         effect->pool = unsafe_impl_from_ID3DXEffectPool(pool);
//         pool->lpVtbl->AddRef(pool);
//     }
//
//     IDirect3DDevice9_AddRef(device);
//     effect->device = device;
//
//     if (skip_constants_string)
//     {
//         if (!(flags & D3DXFX_NOT_CLONEABLE) && !(effect->skip_constants_string = strdup(skip_constants_string)))
//         {
//             hr = E_OUTOFMEMORY;
//             goto fail;
//         }
//
//         if (!(skip_constants_buffer = strdup(skip_constants_string)))
//         {
//             hr = E_OUTOFMEMORY;
//             goto fail;
//         }
//
//         if (!(skip_constants = parse_skip_constants_string(skip_constants_buffer, &skip_constants_count)))
//         {
//             free(skip_constants_buffer);
//             hr = E_OUTOFMEMORY;
//             goto fail;
//         }
//     }
//     offset = read_u32(&ptr);
//     TRACE("Offset: %#x.\n", offset);
//
//     hr = d3dx_parse_effect(effect, ptr, data_size, offset, skip_constants, skip_constants_count);
//     if (hr != D3D_OK)
//     {
//         FIXME("Failed to parse effect.\n");
//         free(skip_constants_buffer);
//         free(skip_constants);
//         goto fail;
//     }
//
//     for (i = 0; i < skip_constants_count; ++i)
//     {
//         struct d3dx_parameter *param;
//         param = get_parameter_by_name(&effect->params, NULL, skip_constants[i]);
//         if (param)
//         {
//             for (j = 0; j < effect->technique_count; ++j)
//             {
//                 if (is_parameter_used(param, &effect->techniques[j]))
//                 {
//                     WARN("skip_constants parameter %s is used in technique %u.\n",
//                             debugstr_a(skip_constants[i]), j);
//                     free(skip_constants_buffer);
//                     free(skip_constants);
//                     hr = D3DERR_INVALIDCALL;
//                     goto fail;
//                 }
//             }
//         }
//         else
//         {
//             TRACE("skip_constants parameter %s not found.\n",
//                     debugstr_a(skip_constants[i]));
//         }
//     }
//
//     free(skip_constants_buffer);
//     free(skip_constants);
//
//     /* initialize defaults - check because of unsupported ascii effects */
//     if (effect->techniques)
//     {
//         effect->active_technique = &effect->techniques[0];
//         effect->active_pass = NULL;
//     }
//
//     return D3D_OK;
//
// fail:
//     if (effect->techniques)
//     {
//         for (i = 0; i < effect->technique_count; ++i)
//             free_technique(&effect->techniques[i]);
//         free(effect->techniques);
//     }
//
//     if (effect->params.parameters)
//     {
//         for (i = 0; i < effect->params.count; ++i)
//             free_top_level_parameter(&effect->params.parameters[i]);
//         free(effect->params.parameters);
//     }
//
//     if (effect->objects)
//     {
//         for (i = 0; i < effect->object_count; ++i)
//             free_object(&effect->objects[i]);
//         free(effect->objects);
//     }
//
//     IDirect3DDevice9_Release(effect->device);
//     if (pool)
//         pool->lpVtbl->Release(pool);
//     free(effect->source);
//     free(effect->skip_constants_string);
//     return hr;
// }
//
// static HRESULT d3dx9_effect_init(struct d3dx_effect *effect, struct IDirect3DDevice9 *device,
//         const char *data, SIZE_T data_size, const D3D_SHADER_MACRO *defines, ID3DInclude *include,
//         UINT flags, ID3DBlob **errors, struct ID3DXEffectPool *pool, const char *skip_constants_string)
// {
// #if D3DX_SDK_VERSION <= 36
//     UINT compile_flags = D3DCOMPILE_ENABLE_BACKWARDS_COMPATIBILITY;
// #else
//     UINT compile_flags = 0;
// #endif
//     ID3DBlob *bytecode = NULL, *temp_errors = NULL;
//     const char *ptr = data;
//     unsigned int tag;
//     HRESULT hr;
//
//     TRACE("effect %p, device %p, data %p, data_size %Iu, defines %p, include %p, flags %#x, errors %p, "
//             "pool %p, skip_constants %s.\n",
//             effect, device, data, data_size, defines, include, flags, errors, pool,
//             debugstr_a(skip_constants_string));
//
//     tag = read_u32(&ptr);
//
//     if (tag == d3dx9_effect_version(9, 1))
//         return d3dx9_effect_init_from_binary(effect, device, data, data_size, flags, pool, skip_constants_string);
//
//     TRACE("HLSL ASCII effect, trying to compile it.\n");
//     compile_flags |= flags & ~(D3DXFX_NOT_CLONEABLE | D3DXFX_LARGEADDRESSAWARE);
//     hr = D3DCompile(data, data_size, NULL, defines, include,
//             NULL, "fx_2_0", compile_flags, 0, &bytecode, &temp_errors);
//     if (FAILED(hr))
//     {
//         WARN("Failed to compile ASCII effect.\n");
//         if (bytecode)
//             ID3D10Blob_Release(bytecode);
//         if (temp_errors)
//         {
//             const char *error_string = ID3D10Blob_GetBufferPointer(temp_errors);
//             const char *string_ptr;
//
//             while (*error_string)
//             {
//                 string_ptr = error_string;
//                 while (*string_ptr && *string_ptr != '\n' && *string_ptr != '\r'
//                        && string_ptr - error_string < 80)
//                     ++string_ptr;
//                 TRACE("%s\n", debugstr_an(error_string, string_ptr - error_string));
//                 error_string = string_ptr;
//                 while (*error_string == '\n' || *error_string == '\r')
//                     ++error_string;
//             }
//         }
//         if (errors)
//             *errors = temp_errors;
//         else if (temp_errors)
//             ID3D10Blob_Release(temp_errors);
//         return hr;
//     }
//     if (!bytecode)
//     {
//         FIXME("No output from effect compilation.\n");
//         return D3DERR_INVALIDCALL;
//     }
//     if (errors)
//         *errors = temp_errors;
//     else if (temp_errors)
//         ID3D10Blob_Release(temp_errors);
//
//     hr = d3dx9_effect_init_from_binary(effect, device, ID3D10Blob_GetBufferPointer(bytecode),
//             ID3D10Blob_GetBufferSize(bytecode), flags, pool, skip_constants_string);
//     ID3D10Blob_Release(bytecode);
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateEffectEx(struct IDirect3DDevice9 *device, const void *srcdata, UINT srcdatalen,
//         const D3DXMACRO *defines, struct ID3DXInclude *include, const char *skip_constants, DWORD flags,
//         struct ID3DXEffectPool *pool, struct ID3DXEffect **effect, struct ID3DXBuffer **compilation_errors)
// {
//     struct d3dx_effect *object;
//     HRESULT hr;
//
//     TRACE("device %p, srcdata %p, srcdatalen %u, defines %p, include %p, "
//             "skip_constants %p, flags %#lx, pool %p, effect %p, compilation_errors %p.\n",
//             device, srcdata, srcdatalen, defines, include,
//             skip_constants, flags, pool, effect, compilation_errors);
//
//     if (effect)
//         *effect = NULL;
//     if (compilation_errors)
//         *compilation_errors = NULL;
//
//     if (!device || !srcdata)
//         return D3DERR_INVALIDCALL;
//
//     if (!srcdatalen)
//         return E_FAIL;
//
//     /* Native dll allows effect to be null so just return D3D_OK after doing basic checks */
//     if (!effect)
//         return D3D_OK;
//
//     object = calloc(1, sizeof(*object));
//     if (!object)
//         return E_OUTOFMEMORY;
//
//     hr = d3dx9_effect_init(object, device, srcdata, srcdatalen, (const D3D_SHADER_MACRO *)defines,
//             (ID3DInclude *)include, flags, (ID3DBlob **)compilation_errors, pool, skip_constants);
//     if (FAILED(hr))
//     {
//         WARN("Failed to create effect object, hr %#lx.\n", hr);
//         free(object);
//         return hr;
//     }
//
//     *effect = &object->ID3DXEffect_iface;
//
//     TRACE("Created ID3DXEffect %p\n", object);
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXCreateEffect(struct IDirect3DDevice9 *device, const void *data, UINT data_size,
//         const D3DXMACRO *defines, struct ID3DXInclude *include, DWORD flags,
//         struct ID3DXEffectPool *pool, struct ID3DXEffect **effect, struct ID3DXBuffer **messages)
// {
//     TRACE("device %p, data %p, data_size %u, defines %p, include %p, flags %#lx, pool %p, "
//             "effect %p, messages %p.\n", device, data, data_size, defines,
//             include, flags, pool, effect, messages);
//
//     return D3DXCreateEffectEx(device, data, data_size, defines, include, NULL, flags, pool, effect, messages);
// }
//
// static HRESULT d3dx9_effect_compiler_init(struct ID3DXEffectCompilerImpl *compiler,
//         const char *data, SIZE_T data_size, const D3D_SHADER_MACRO *defines, ID3DInclude *include,
//         UINT eflags, ID3DBlob **messages)
// {
//     TRACE("compiler %p, data %p, data_size %Iu, defines %p, include %p, eflags %#x, messages %p.\n",
//             compiler, data, data_size, defines, include, eflags, messages);
//
//     compiler->ID3DXEffectCompiler_iface.lpVtbl = &ID3DXEffectCompiler_Vtbl;
//     compiler->ref = 1;
//
//     FIXME("ID3DXEffectCompiler implementation is only a stub.\n");
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXCreateEffectCompiler(const char *data, UINT data_size, const D3DXMACRO *defines,
//         ID3DXInclude *include, DWORD flags, ID3DXEffectCompiler **compiler, ID3DXBuffer **messages)
// {
//     struct ID3DXEffectCompilerImpl *object;
//     HRESULT hr;
//
//     TRACE("data %p, data_size %u, defines %p, include %p, flags %#lx, compiler %p, messages %p.\n",
//             data, data_size, defines, include, flags, compiler, messages);
//
//     if (!data || !compiler)
//     {
//         WARN("Invalid arguments supplied\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     object = calloc(1, sizeof(*object));
//     if (!object)
//         return E_OUTOFMEMORY;
//
//     hr = d3dx9_effect_compiler_init(object, data, data_size, (const D3D_SHADER_MACRO *)defines,
//             (ID3DInclude *)include, flags, (ID3DBlob **)messages);
//     if (FAILED(hr))
//     {
//         WARN("Failed to initialize effect compiler\n");
//         free(object);
//         return hr;
//     }
//
//     *compiler = &object->ID3DXEffectCompiler_iface;
//
//     TRACE("Created ID3DXEffectCompiler %p\n", object);
//
//     return D3D_OK;
// }
//
// /*** IUnknown methods ***/
// static HRESULT WINAPI d3dx_effect_pool_QueryInterface(ID3DXEffectPool *iface, REFIID riid, void **object)
// {
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_IUnknown) ||
//         IsEqualGUID(riid, &IID_ID3DXEffectPool))
//     {
//         iface->lpVtbl->AddRef(iface);
//         *object = iface;
//         return S_OK;
//     }
//
//     WARN("Interface %s not found\n", debugstr_guid(riid));
//
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI d3dx_effect_pool_AddRef(ID3DXEffectPool *iface)
// {
//     struct d3dx_effect_pool *pool = impl_from_ID3DXEffectPool(iface);
//     ULONG refcount = InterlockedIncrement(&pool->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", pool, refcount);
//
//     return refcount;
// }
//
// static void free_effect_pool(struct d3dx_effect_pool *pool)
// {
//     unsigned int i;
//
//     for (i = 0; i < pool->size; ++i)
//     {
//         if (pool->shared_data[i].count)
//         {
//             unsigned int j;
//
//             WARN("Releasing pool with referenced parameters.\n");
//
//             param_set_data_pointer(&pool->shared_data[i].parameters[0]->param, NULL, FALSE, TRUE);
//             pool->shared_data[i].parameters[0]->shared_data = NULL;
//
//             for (j = 1; j < pool->shared_data[i].count; ++j)
//             {
//                 walk_parameter_tree(&pool->shared_data[i].parameters[j]->param, param_zero_data_func, NULL);
//                 pool->shared_data[i].parameters[j]->shared_data = NULL;
//             }
//             free(pool->shared_data[i].parameters);
//         }
//     }
//     free(pool->shared_data);
//     free(pool);
// }
//
// static ULONG WINAPI d3dx_effect_pool_Release(ID3DXEffectPool *iface)
// {
//     struct d3dx_effect_pool *pool = impl_from_ID3DXEffectPool(iface);
//     ULONG refcount = InterlockedDecrement(&pool->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", pool, refcount);
//
//     if (!refcount)
//         free_effect_pool(pool);
//
//     return refcount;
// }
//
// static const struct ID3DXEffectPoolVtbl ID3DXEffectPool_Vtbl =
// {
//     /*** IUnknown methods ***/
//     d3dx_effect_pool_QueryInterface,
//     d3dx_effect_pool_AddRef,
//     d3dx_effect_pool_Release
// };
//
// static inline struct d3dx_effect_pool *unsafe_impl_from_ID3DXEffectPool(ID3DXEffectPool *iface)
// {
//     if (!iface)
//         return NULL;
//
//     assert(iface->lpVtbl == &ID3DXEffectPool_Vtbl);
//     return impl_from_ID3DXEffectPool(iface);
// }
//
// HRESULT WINAPI D3DXCreateEffectPool(ID3DXEffectPool **pool)
// {
//     struct d3dx_effect_pool *object;
//
//     TRACE("pool %p.\n", pool);
//
//     if (!pool)
//         return D3DERR_INVALIDCALL;
//
//     object = calloc(1, sizeof(*object));
//     if (!object)
//         return E_OUTOFMEMORY;
//
//     object->ID3DXEffectPool_iface.lpVtbl = &ID3DXEffectPool_Vtbl;
//     object->refcount = 1;
//
//     *pool = &object->ID3DXEffectPool_iface;
//
//     return S_OK;
// }
//
// HRESULT WINAPI D3DXCreateEffectFromFileExW(struct IDirect3DDevice9 *device, const WCHAR *srcfile,
//         const D3DXMACRO *defines, struct ID3DXInclude *include, const char *skipconstants, DWORD flags,
//         struct ID3DXEffectPool *pool, struct ID3DXEffect **effect, struct ID3DXBuffer **messages)
// {
//     struct d3dx_include_from_file include_from_file;
//     const void *buffer;
//     unsigned int size;
//     char *filename_a;
//     HRESULT ret;
//
//     TRACE("device %p, srcfile %s, defines %p, include %p, skipconstants %s, "
//             "flags %#lx, pool %p, effect %p, messages %p.\n",
//             device, debugstr_w(srcfile), defines, include, debugstr_a(skipconstants),
//             flags, pool, effect, messages);
//
//     if (!device || !srcfile)
//         return D3DERR_INVALIDCALL;
//
//     if (!include)
//     {
//         include_from_file.ID3DXInclude_iface.lpVtbl = &d3dx_include_from_file_vtbl;
//         include = &include_from_file.ID3DXInclude_iface;
//     }
//
//     size = WideCharToMultiByte(CP_ACP, 0, srcfile, -1, NULL, 0, NULL, NULL);
//     filename_a = malloc(size);
//     if (!filename_a)
//         return E_OUTOFMEMORY;
//     WideCharToMultiByte(CP_ACP, 0, srcfile, -1, filename_a, size, NULL, NULL);
//
//     EnterCriticalSection(&from_file_mutex);
//     ret = ID3DXInclude_Open(include, D3DXINC_LOCAL, filename_a, NULL, &buffer, &size);
//     if (FAILED(ret))
//     {
//         LeaveCriticalSection(&from_file_mutex);
//         free(filename_a);
//         return D3DXERR_INVALIDDATA;
//     }
//
//     ret = D3DXCreateEffectEx(device, buffer, size, defines, include, skipconstants, flags, pool,
//             effect, messages);
//
//     ID3DXInclude_Close(include, buffer);
//     LeaveCriticalSection(&from_file_mutex);
//     free(filename_a);
//     return ret;
// }
//
// HRESULT WINAPI D3DXCreateEffectFromFileExA(struct IDirect3DDevice9 *device, const char *srcfile,
//         const D3DXMACRO *defines, struct ID3DXInclude *include, const char *skipconstants, DWORD flags,
//         struct ID3DXEffectPool *pool, struct ID3DXEffect **effect, struct ID3DXBuffer **messages)
// {
//     WCHAR *srcfileW;
//     HRESULT ret;
//     DWORD len;
//
//     TRACE("device %p, srcfile %s, defines %p, include %p, skipconstants %s, "
//             "flags %#lx, pool %p, effect %p, messages %p.\n",
//             device, debugstr_a(srcfile), defines, include, debugstr_a(skipconstants),
//             flags, pool, effect, messages);
//
//     if (!srcfile)
//         return D3DERR_INVALIDCALL;
//
//     len = MultiByteToWideChar(CP_ACP, 0, srcfile, -1, NULL, 0);
//     if (!(srcfileW = malloc(len * sizeof(*srcfileW))))
//         return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, srcfile, -1, srcfileW, len);
//
//     ret = D3DXCreateEffectFromFileExW(device, srcfileW, defines, include, skipconstants, flags, pool, effect, messages);
//     free(srcfileW);
//
//     return ret;
// }
//
// HRESULT WINAPI D3DXCreateEffectFromFileW(struct IDirect3DDevice9 *device, const WCHAR *srcfile,
//         const D3DXMACRO *defines, struct ID3DXInclude *include, DWORD flags, struct ID3DXEffectPool *pool,
//         struct ID3DXEffect **effect, struct ID3DXBuffer **messages)
// {
//     TRACE("(void): relay\n");
//     return D3DXCreateEffectFromFileExW(device, srcfile, defines, include, NULL, flags, pool,
//             effect, messages);
// }
//
// HRESULT WINAPI D3DXCreateEffectFromFileA(struct IDirect3DDevice9 *device, const char *srcfile,
//         const D3DXMACRO *defines, struct ID3DXInclude *include, DWORD flags, struct ID3DXEffectPool *pool,
//         struct ID3DXEffect **effect, struct ID3DXBuffer **messages)
// {
//     TRACE("(void): relay\n");
//     return D3DXCreateEffectFromFileExA(device, srcfile, defines, include, NULL, flags, pool,
//             effect, messages);
// }
//
// HRESULT WINAPI D3DXCreateEffectFromResourceExW(struct IDirect3DDevice9 *device, HMODULE srcmodule,
//         const WCHAR *srcresource, const D3DXMACRO *defines, struct ID3DXInclude *include, const char *skipconstants,
//         DWORD flags, struct ID3DXEffectPool *pool, struct ID3DXEffect **effect, struct ID3DXBuffer **messages)
// {
//     HRSRC resinfo;
//     void *buffer;
//     DWORD size;
//
//     TRACE("device %p, srcmodule %p, srcresource %s, defines %p, include %p, skipconstants %s, "
//             "flags %#lx, pool %p, effect %p, messages %p.\n",
//             device, srcmodule, debugstr_w(srcresource), defines, include, debugstr_a(skipconstants),
//             flags, pool, effect, messages);
//
//     if (!device)
//         return D3DERR_INVALIDCALL;
//
//     if (!(resinfo = FindResourceW(srcmodule, srcresource, (const WCHAR *)RT_RCDATA)))
//         return D3DXERR_INVALIDDATA;
//
//     if (FAILED(load_resource_into_memory(srcmodule, resinfo, &buffer, &size)))
//         return D3DXERR_INVALIDDATA;
//
//     return D3DXCreateEffectEx(device, buffer, size, defines, include,
//             skipconstants, flags, pool, effect, messages);
// }
//
// HRESULT WINAPI D3DXCreateEffectFromResourceExA(struct IDirect3DDevice9 *device, HMODULE srcmodule,
//         const char *srcresource, const D3DXMACRO *defines, struct ID3DXInclude *include,
//         const char *skipconstants, DWORD flags, struct ID3DXEffectPool *pool,
//         struct ID3DXEffect **effect, struct ID3DXBuffer **messages)
// {
//     HRSRC resinfo;
//     void *buffer;
//     DWORD size;
//
//     TRACE("device %p, srcmodule %p, srcresource %s, defines %p, include %p, skipconstants %s, "
//             "flags %#lx, pool %p, effect %p, messages %p.\n",
//             device, srcmodule, debugstr_a(srcresource), defines, include, debugstr_a(skipconstants),
//             flags, pool, effect, messages);
//
//     if (!device)
//         return D3DERR_INVALIDCALL;
//
//     if (!(resinfo = FindResourceA(srcmodule, srcresource, (const char *)RT_RCDATA)))
//         return D3DXERR_INVALIDDATA;
//
//     if (FAILED(load_resource_into_memory(srcmodule, resinfo, &buffer, &size)))
//         return D3DXERR_INVALIDDATA;
//
//     return D3DXCreateEffectEx(device, buffer, size, defines, include,
//             skipconstants, flags, pool, effect, messages);
// }
//
// HRESULT WINAPI D3DXCreateEffectFromResourceW(struct IDirect3DDevice9 *device, HMODULE srcmodule,
//         const WCHAR *srcresource, const D3DXMACRO *defines, struct ID3DXInclude *include, DWORD flags,
//         struct ID3DXEffectPool *pool, struct ID3DXEffect **effect, struct ID3DXBuffer **messages)
// {
//     TRACE("(void): relay\n");
//     return D3DXCreateEffectFromResourceExW(device, srcmodule, srcresource, defines, include, NULL,
//             flags, pool, effect, messages);
// }
//
// HRESULT WINAPI D3DXCreateEffectFromResourceA(struct IDirect3DDevice9 *device, HMODULE srcmodule,
//         const char *srcresource, const D3DXMACRO *defines, struct ID3DXInclude *include, DWORD flags,
//         struct ID3DXEffectPool *pool, struct ID3DXEffect **effect, struct ID3DXBuffer **messages)
// {
//     TRACE("(void): relay\n");
//     return D3DXCreateEffectFromResourceExA(device, srcmodule, srcresource, defines, include, NULL,
//             flags, pool, effect, messages);
// }
//
// HRESULT WINAPI D3DXCreateEffectCompilerFromFileW(const WCHAR *srcfile, const D3DXMACRO *defines,
//         ID3DXInclude *include, DWORD flags, ID3DXEffectCompiler **compiler, ID3DXBuffer **messages)
// {
//     void *buffer;
//     HRESULT ret;
//     DWORD size;
//
//     TRACE("srcfile %s, defines %p, include %p, flags %#lx, compiler %p, messages %p.\n",
//             debugstr_w(srcfile), defines, include, flags, compiler, messages);
//
//     if (!srcfile)
//         return D3DERR_INVALIDCALL;
//
//     ret = map_view_of_file(srcfile, &buffer, &size);
//
//     if (FAILED(ret))
//         return D3DXERR_INVALIDDATA;
//
//     ret = D3DXCreateEffectCompiler(buffer, size, defines, include, flags, compiler, messages);
//     UnmapViewOfFile(buffer);
//
//     return ret;
// }
//
// HRESULT WINAPI D3DXCreateEffectCompilerFromFileA(const char *srcfile, const D3DXMACRO *defines,
//         ID3DXInclude *include, DWORD flags, ID3DXEffectCompiler **compiler, ID3DXBuffer **messages)
// {
//     WCHAR *srcfileW;
//     HRESULT ret;
//     DWORD len;
//
//     TRACE("srcfile %s, defines %p, include %p, flags %#lx, compiler %p, messages %p.\n",
//             debugstr_a(srcfile), defines, include, flags, compiler, messages);
//
//     if (!srcfile)
//         return D3DERR_INVALIDCALL;
//
//     len = MultiByteToWideChar(CP_ACP, 0, srcfile, -1, NULL, 0);
//     if (!(srcfileW = malloc(len * sizeof(*srcfileW))))
//         return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, srcfile, -1, srcfileW, len);
//
//     ret = D3DXCreateEffectCompilerFromFileW(srcfileW, defines, include, flags, compiler, messages);
//     free(srcfileW);
//
//     return ret;
// }
//
// HRESULT WINAPI D3DXCreateEffectCompilerFromResourceA(HMODULE srcmodule, const char *srcresource,
//         const D3DXMACRO *defines, ID3DXInclude *include, DWORD flags,
//         ID3DXEffectCompiler **compiler, ID3DXBuffer **messages)
// {
//     HRSRC resinfo;
//     void *buffer;
//     DWORD size;
//
//     TRACE("srcmodule %p, srcresource %s, defines %p, include %p, flags %#lx, compiler %p, messages %p.\n",
//             srcmodule, debugstr_a(srcresource), defines, include, flags, compiler, messages);
//
//     if (!(resinfo = FindResourceA(srcmodule, srcresource, (const char *)RT_RCDATA)))
//         return D3DXERR_INVALIDDATA;
//
//     if (FAILED(load_resource_into_memory(srcmodule, resinfo, &buffer, &size)))
//         return D3DXERR_INVALIDDATA;
//
//     return D3DXCreateEffectCompiler(buffer, size, defines, include, flags, compiler, messages);
// }
//
// HRESULT WINAPI D3DXCreateEffectCompilerFromResourceW(HMODULE srcmodule, const WCHAR *srcresource,
//         const D3DXMACRO *defines, ID3DXInclude *include, DWORD flags,
//         ID3DXEffectCompiler **compiler, ID3DXBuffer **messages)
// {
//     HRSRC resinfo;
//     void *buffer;
//     DWORD size;
//
//     TRACE("srcmodule %p, srcresource %s, defines %p, include %p, flags %#lx, compiler %p, messages %p.\n",
//             srcmodule, debugstr_w(srcresource), defines, include, flags, compiler, messages);
//
//     if (!(resinfo = FindResourceW(srcmodule, srcresource, (const WCHAR *)RT_RCDATA)))
//         return D3DXERR_INVALIDDATA;
//
//     if (FAILED(load_resource_into_memory(srcmodule, resinfo, &buffer, &size)))
//         return D3DXERR_INVALIDDATA;
//
//     return D3DXCreateEffectCompiler(buffer, size, defines, include, flags, compiler, messages);
// }
//
// HRESULT WINAPI D3DXDisassembleEffect(ID3DXEffect *effect, BOOL enable_color_code, ID3DXBuffer **disassembly)
// {
//     FIXME("(%p, %u, %p): stub\n", effect, enable_color_code, disassembly);
//
//     return D3DXERR_INVALIDDATA;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
