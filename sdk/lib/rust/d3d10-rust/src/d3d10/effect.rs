use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_23 {
    pub state: d3d10_effect_state_object_variable,
    pub shader: d3d10_effect_shader_variable,
    pub buffer: d3d10_effect_buffer_variable,
    pub resource: d3d10_effect_resource_variable,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_30 {
    pub rasterizer: *mut ID3D10RasterizerState,
    pub depth_stencil: *mut ID3D10DepthStencilState,
    pub blend: *mut ID3D10BlendState,
    pub sampler: *mut ID3D10SamplerState,
    pub object: *mut IUnknown,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_31 {
    pub rasterizer: D3D10_RASTERIZER_DESC,
    pub depth_stencil: D3D10_DEPTH_STENCIL_DESC,
    pub blend: D3D10_BLEND_DESC,
    pub sampler: d3d10_effect_sampler_desc,
}

static mut null_technique: d3d10_effect_technique = unsafe {
    d3d10_effect_technique {
        ID3D10EffectTechnique_iface: ID3D10EffectTechnique {
            lpVtbl: &raw const d3d10_effect_technique_vtbl,
        },
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        pass_count: 0,
        passes: ::core::ptr::null::<d3d10_effect_pass>() as *mut d3d10_effect_pass,
    }
};

static mut null_pass: d3d10_effect_pass = unsafe {
    d3d10_effect_pass {
        ID3D10EffectPass_iface: ID3D10EffectPass {
            lpVtbl: &raw const d3d10_effect_pass_vtbl,
        },
        technique: ::core::ptr::null::<d3d10_effect_technique>() as *mut d3d10_effect_technique,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        dependencies: d3d10_effect_prop_dependencies {
            entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
            count: 0,
            capacity: 0,
        },
        vs: d3d10_effect_pass_shader_desc {
            shader: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
            index: 0,
        },
        ps: d3d10_effect_pass_shader_desc {
            shader: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
            index: 0,
        },
        gs: d3d10_effect_pass_shader_desc {
            shader: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
            index: 0,
        },
        rasterizer: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        depth_stencil: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        blend: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        stencil_ref: 0,
        sample_mask: 0,
        blend_factor: [0.; 4],
    }
};

static mut null_type: d3d10_effect_type = unsafe {
    d3d10_effect_type {
        ID3D10EffectType_iface: ID3D10EffectType {
            lpVtbl: &raw const d3d10_effect_type_vtbl,
        },
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        basetype: D3D_SVT_VOID,
        type_class: D3D_SVC_SCALAR,
        flags: 0,
        id: 0,
        entry: rb_entry {
            parent: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
            left: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
            right: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
            flags: 0,
        },
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        element_count: 0,
        size_unpacked: 0,
        stride: 0,
        size_packed: 0,
        member_count: 0,
        column_count: 0,
        row_count: 0,
        elementtype: ::core::ptr::null::<d3d10_effect_type>() as *mut d3d10_effect_type,
        members: ::core::ptr::null::<d3d10_effect_type_member>() as *mut d3d10_effect_type_member,
    }
};

static mut null_local_buffer: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_constant_buffer_vtbl as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut null_variable: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_variable_vtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut null_scalar_variable: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_scalar_variable_vtbl as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut null_vector_variable: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_vector_variable_vtbl as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut null_matrix_variable: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_matrix_variable_vtbl as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut null_string_variable: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_string_variable_vtbl as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut null_render_target_view_variable: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_render_target_view_variable_vtbl
                as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut null_depth_stencil_view_variable: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_depth_stencil_view_variable_vtbl
                as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut null_shader_variable: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_shader_variable_vtbl as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut null_blend_variable: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_blend_variable_vtbl as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut null_depth_stencil_variable: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_depth_stencil_variable_vtbl
                as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut null_rasterizer_variable: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_rasterizer_variable_vtbl
                as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut null_sampler_variable: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_sampler_variable_vtbl
                as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut null_srvs: [*mut ID3D10ShaderResourceView; 128] =
    [::core::ptr::null::<ID3D10ShaderResourceView>() as *mut ID3D10ShaderResourceView; 128];

static mut null_shader_resource_variable: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_shader_resource_variable_vtbl
                as *mut ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const null_type as *mut d3d10_effect_type,
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { resource: d3d10_effect_resource_variable {
                srv: &raw const null_srvs as *mut *mut ID3D10ShaderResourceView,
                parent: 0,
            },
        },
    }
};

static mut anonymous_name: [::core::ffi::c_char; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"$Anonymous\0") };

static mut anonymous_vertexshader_name: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"vertexshader\0") };

static mut anonymous_pixelshader_name: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"pixelshader\0") };

static mut anonymous_geometryshader_name: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"geometryshader\0") };

static mut anonymous_vs_type: d3d10_effect_type = unsafe {
    d3d10_effect_type {
        ID3D10EffectType_iface: ID3D10EffectType {
            lpVtbl: &raw const d3d10_effect_type_vtbl,
        },
        name: &raw const anonymous_vertexshader_name as *mut ::core::ffi::c_char,
        basetype: D3D10_SVT_VERTEXSHADER,
        type_class: D3D10_SVC_OBJECT,
        flags: 0,
        id: 0,
        entry: rb_entry {
            parent: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
            left: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
            right: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
            flags: 0,
        },
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        element_count: 0,
        size_unpacked: 0,
        stride: 0,
        size_packed: 0,
        member_count: 0,
        column_count: 0,
        row_count: 0,
        elementtype: ::core::ptr::null::<d3d10_effect_type>() as *mut d3d10_effect_type,
        members: ::core::ptr::null::<d3d10_effect_type_member>() as *mut d3d10_effect_type_member,
    }
};

static mut anonymous_ps_type: d3d10_effect_type = unsafe {
    d3d10_effect_type {
        ID3D10EffectType_iface: ID3D10EffectType {
            lpVtbl: &raw const d3d10_effect_type_vtbl,
        },
        name: &raw const anonymous_pixelshader_name as *mut ::core::ffi::c_char,
        basetype: D3D10_SVT_PIXELSHADER,
        type_class: D3D10_SVC_OBJECT,
        flags: 0,
        id: 0,
        entry: rb_entry {
            parent: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
            left: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
            right: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
            flags: 0,
        },
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        element_count: 0,
        size_unpacked: 0,
        stride: 0,
        size_packed: 0,
        member_count: 0,
        column_count: 0,
        row_count: 0,
        elementtype: ::core::ptr::null::<d3d10_effect_type>() as *mut d3d10_effect_type,
        members: ::core::ptr::null::<d3d10_effect_type_member>() as *mut d3d10_effect_type_member,
    }
};

static mut anonymous_gs_type: d3d10_effect_type = unsafe {
    d3d10_effect_type {
        ID3D10EffectType_iface: ID3D10EffectType {
            lpVtbl: &raw const d3d10_effect_type_vtbl,
        },
        name: &raw const anonymous_geometryshader_name as *mut ::core::ffi::c_char,
        basetype: D3D10_SVT_GEOMETRYSHADER,
        type_class: D3D10_SVC_OBJECT,
        flags: 0,
        id: 0,
        entry: rb_entry {
            parent: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
            left: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
            right: ::core::ptr::null::<rb_entry>() as *mut rb_entry,
            flags: 0,
        },
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        element_count: 0,
        size_unpacked: 0,
        stride: 0,
        size_packed: 0,
        member_count: 0,
        column_count: 0,
        row_count: 0,
        elementtype: ::core::ptr::null::<d3d10_effect_type>() as *mut d3d10_effect_type,
        members: ::core::ptr::null::<d3d10_effect_type_member>() as *mut d3d10_effect_type_member,
    }
};

static mut anonymous_vs: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_shader_variable_vtbl as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const anonymous_vs_type as *mut d3d10_effect_type,
        name: &raw const anonymous_name as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut anonymous_ps: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_shader_variable_vtbl as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const anonymous_ps_type as *mut d3d10_effect_type,
        name: &raw const anonymous_name as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut anonymous_gs: d3d10_effect_variable = unsafe {
    d3d10_effect_variable {
        ID3D10EffectVariable_iface: ID3D10EffectVariable {
            lpVtbl: &raw const d3d10_effect_shader_variable_vtbl as *const ID3D10EffectVariableVtbl,
        },
        buffer: &raw const null_local_buffer as *mut d3d10_effect_variable,
        type_: &raw const anonymous_gs_type as *mut d3d10_effect_type,
        name: &raw const anonymous_name as *mut ::core::ffi::c_char,
        semantic: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        buffer_offset: 0,
        flag: 0,
        data_size: 0,
        explicit_bind_point: 0,
        effect: ::core::ptr::null::<d3d10_effect>() as *mut d3d10_effect,
        elements: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        members: ::core::ptr::null::<d3d10_effect_variable>() as *mut d3d10_effect_variable,
        annotations: d3d10_effect_annotations {
            elements: ::core::ptr::null_mut::<d3d10_effect_variable>(),
            count: 0,
        },
        u: d3d10_effect_variable__bindgen_ty_1 { state: d3d10_effect_state_object_variable {
                desc: d3d10_effect_state_object_variable__bindgen_ty_1 { rasterizer: D3D10_RASTERIZER_DESC {
                        FillMode: 0 as D3D10_FILL_MODE,
                        CullMode: 0 as D3D10_CULL_MODE,
                        FrontCounterClockwise: 0,
                        DepthBias: 0,
                        DepthBiasClamp: 0.,
                        SlopeScaledDepthBias: 0.,
                        DepthClipEnable: 0,
                        ScissorEnable: 0,
                        MultisampleEnable: 0,
                        AntialiasedLineEnable: 0,
                    },
                },
                object: d3d10_effect_state_object_variable__bindgen_ty_2 { rasterizer: ::core::ptr::null_mut::<ID3D10RasterizerState>(),
                },
                index: 0,
                dependencies: d3d10_effect_prop_dependencies {
                    entries: (::core::ptr::null_mut::<d3d10_effect_prop_dependency>()).cast(),
                    count: 0,
                    capacity: 0,
                },
            },
        },
    }
};

static mut preshader_ops: [preshader_op_info; 49] = unsafe {
    [
        preshader_op_info {
            opcode: 0x100 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"mov\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_mov
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x101 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"neg\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_neg
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x103 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"rcp\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_rcp
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x104 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"frc\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_frc
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x105 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"exp\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_exp
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x106 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"log\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_log
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x107 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"rsq\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_rsq
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x108 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"sin\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_sin
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x109 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"cos\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_cos
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x10a as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"asin\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_asin
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x10b as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"acos\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_acos
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x10c as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"atan\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_atan
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x112 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"sqrt\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_sqrt
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x120 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"ineg\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_ineg
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x121 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"not\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_not
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x130 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"itof\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_itof
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x131 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"utof\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_utof
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x133 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"ftou\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_ftou
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x137 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"ftob\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_ftob
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x139 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"floor\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_floor
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x13a as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"ceil\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_ceil
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x200 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"min\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_min
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x201 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"max\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_max
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x204 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"add\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_add
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x205 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"mul\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_mul
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x206 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"atan2\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_atan2
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x208 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"div\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_div
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x210 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"bilt\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_bilt
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x211 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"bige\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_bige
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x212 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"bieq\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_bieq
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x213 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"bine\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_bine
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x214 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"buge\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_buge
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x215 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"bult\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_bult
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x216 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"iadd\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_iadd
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x219 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"imul\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_imul
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x21a as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"udiv\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_udiv
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x21d as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"imin\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_imin
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x21e as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"imax\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_imax
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x21f as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"umin\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_umin
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x220 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"umax\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_umax
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x230 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"and\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_and
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x231 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"or\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_or
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x233 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"xor\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_xor
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x234 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"ishl\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_ishl
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x235 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"ishr\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_ishr
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x236 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"ushr\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_ushr
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x301 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"movc\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_movc
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x500 as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"dot\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            func: Some(
                pres_dot
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
        preshader_op_info {
            opcode: 0x70e as ::core::ffi::c_int,
            name: ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(
                *b"d3ds_dotswiz\0\0\0\0",
            ),
            func: Some(
                pres_dotswiz
                    as unsafe extern "C" fn(
                        *mut *mut ::core::ffi::c_float,
                        ::core::ffi::c_uint,
                        *const preshader_instr,
                    ) -> (),
            ),
        },
    ]
};

static mut property_infos: [d3d10_effect_state_property_info; 56] = [
    d3d10_effect_state_property_info {
        name: b"Pass.RasterizerState\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_RASTERIZER,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_PASS,
        offset: core::mem::offset_of!(d3d10_effect_pass, rasterizer) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"Pass.DepthStencilState\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_DEPTHSTENCIL,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_PASS,
        offset: core::mem::offset_of!(d3d10_effect_pass, depth_stencil) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"Pass.BlendState\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_BLEND,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_PASS,
        offset: core::mem::offset_of!(d3d10_effect_pass, blend) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"Pass.RenderTargets\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_RENDERTARGETVIEW,
        size: 1 as UINT,
        count: 8 as UINT,
        container_type: D3D10_C_PASS,
        offset: !(0 as ::core::ffi::c_uint) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"Pass.DepthStencilView\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_DEPTHSTENCILVIEW,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_PASS,
        offset: !(0 as ::core::ffi::c_uint) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"Pass.Unknown5\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_VOID,
        size: 0 as UINT,
        count: 0 as UINT,
        container_type: D3D10_C_PASS,
        offset: !(0 as ::core::ffi::c_uint) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"Pass.VertexShader\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_VERTEXSHADER,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_PASS,
        offset: core::mem::offset_of!(d3d10_effect_pass, vs.shader) as LONG,
        index_offset: core::mem::offset_of!(d3d10_effect_pass, vs.index) as LONG,
    },
    d3d10_effect_state_property_info {
        name: b"Pass.PixelShader\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_PIXELSHADER,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_PASS,
        offset: core::mem::offset_of!(d3d10_effect_pass, ps.shader) as LONG,
        index_offset: core::mem::offset_of!(d3d10_effect_pass, ps.index) as LONG,
    },
    d3d10_effect_state_property_info {
        name: b"Pass.GeometryShader\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_GEOMETRYSHADER,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_PASS,
        offset: core::mem::offset_of!(d3d10_effect_pass, gs.shader) as LONG,
        index_offset: core::mem::offset_of!(d3d10_effect_pass, gs.index) as LONG,
    },
    d3d10_effect_state_property_info {
        name: b"Pass.StencilRef\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_UINT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_PASS,
        offset: core::mem::offset_of!(d3d10_effect_pass, stencil_ref) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"Pass.BlendFactor\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_FLOAT,
        size: 4 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_PASS,
        offset: core::mem::offset_of!(d3d10_effect_pass, blend_factor) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"Pass.SampleMask\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_UINT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_PASS,
        offset: core::mem::offset_of!(d3d10_effect_pass, sample_mask) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"RasterizerState.FillMode\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_RASTERIZER,
        offset: core::mem::offset_of!(D3D10_RASTERIZER_DESC, FillMode) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"RasterizerState.CullMode\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_RASTERIZER,
        offset: core::mem::offset_of!(D3D10_RASTERIZER_DESC, CullMode) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"RasterizerState.FrontCounterClockwise\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_BOOL,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_RASTERIZER,
        offset: core::mem::offset_of!(D3D10_RASTERIZER_DESC, FrontCounterClockwise) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"RasterizerState.DepthBias\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_RASTERIZER,
        offset: core::mem::offset_of!(D3D10_RASTERIZER_DESC, DepthBias) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"RasterizerState.DepthBiasClamp\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_FLOAT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_RASTERIZER,
        offset: core::mem::offset_of!(D3D10_RASTERIZER_DESC, DepthBiasClamp) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"RasterizerState.SlopeScaledDepthBias\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_FLOAT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_RASTERIZER,
        offset: core::mem::offset_of!(D3D10_RASTERIZER_DESC, SlopeScaledDepthBias) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"RasterizerState.DepthClipEnable\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_BOOL,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_RASTERIZER,
        offset: core::mem::offset_of!(D3D10_RASTERIZER_DESC, DepthClipEnable) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"RasterizerState.ScissorEnable\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_BOOL,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_RASTERIZER,
        offset: core::mem::offset_of!(D3D10_RASTERIZER_DESC, ScissorEnable) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"RasterizerState.MultisampleEnable\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_BOOL,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_RASTERIZER,
        offset: core::mem::offset_of!(D3D10_RASTERIZER_DESC, MultisampleEnable) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"RasterizerState.AntialiasedLineEnable\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_BOOL,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_RASTERIZER,
        offset: core::mem::offset_of!(D3D10_RASTERIZER_DESC, AntialiasedLineEnable) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.DepthEnable\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_BOOL,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, DepthEnable) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.DepthWriteMask\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, DepthWriteMask) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.DepthFunc\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, DepthFunc) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.StencilEnable\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_BOOL,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, StencilEnable) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.StencilReadMask\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_UINT8,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, StencilReadMask) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.StencilWriteMask\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_UINT8,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, StencilWriteMask) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.FrontFaceStencilFail\0" as *const u8
            as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, FrontFace.StencilFailOp) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.FrontFaceStencilDepthFail\0" as *const u8
            as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, FrontFace.StencilDepthFailOp) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.FrontFaceStencilPass\0" as *const u8
            as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, FrontFace.StencilPassOp) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.FrontFaceStencilFunc\0" as *const u8
            as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, FrontFace.StencilFunc) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.BackFaceStencilFail\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, BackFace.StencilFailOp) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.BackFaceStencilDepthFail\0" as *const u8
            as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, BackFace.StencilDepthFailOp) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.BackFaceStencilPass\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, BackFace.StencilPassOp) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"DepthStencilState.BackFaceStencilFunc\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_DEPTHSTENCIL,
        offset: core::mem::offset_of!(D3D10_DEPTH_STENCIL_DESC, BackFace.StencilFunc) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"BlendState.AlphaToCoverageEnable\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_BOOL,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_BLEND,
        offset: core::mem::offset_of!(D3D10_BLEND_DESC, AlphaToCoverageEnable) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"BlendState.BlendEnable\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_BOOL,
        size: 1 as UINT,
        count: 8 as UINT,
        container_type: D3D10_C_BLEND,
        offset: core::mem::offset_of!(D3D10_BLEND_DESC, BlendEnable) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"BlendState.SrcBlend\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_BLEND,
        offset: core::mem::offset_of!(D3D10_BLEND_DESC, SrcBlend) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"BlendState.DestBlend\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_BLEND,
        offset: core::mem::offset_of!(D3D10_BLEND_DESC, DestBlend) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"BlendState.BlendOp\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_BLEND,
        offset: core::mem::offset_of!(D3D10_BLEND_DESC, BlendOp) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"BlendState.SrcBlendAlpha\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_BLEND,
        offset: core::mem::offset_of!(D3D10_BLEND_DESC, SrcBlendAlpha) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"BlendState.DestBlendAlpha\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_BLEND,
        offset: core::mem::offset_of!(D3D10_BLEND_DESC, DestBlendAlpha) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"BlendState.BlendOpAlpha\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_BLEND,
        offset: core::mem::offset_of!(D3D10_BLEND_DESC, BlendOpAlpha) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"BlendState.RenderTargetWriteMask\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_UINT8,
        size: 1 as UINT,
        count: 8 as UINT,
        container_type: D3D10_C_BLEND,
        offset: core::mem::offset_of!(D3D10_BLEND_DESC, RenderTargetWriteMask) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"SamplerState.Filter\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_SAMPLER,
        offset: core::mem::offset_of!(d3d10_effect_sampler_desc, desc.Filter) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"SamplerState.AddressU\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_SAMPLER,
        offset: core::mem::offset_of!(d3d10_effect_sampler_desc, desc.AddressU) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"SamplerState.AddressV\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_SAMPLER,
        offset: core::mem::offset_of!(d3d10_effect_sampler_desc, desc.AddressV) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"SamplerState.AddressW\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_SAMPLER,
        offset: core::mem::offset_of!(d3d10_effect_sampler_desc, desc.AddressW) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"SamplerState.MipLODBias\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_FLOAT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_SAMPLER,
        offset: core::mem::offset_of!(d3d10_effect_sampler_desc, desc.MipLODBias) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"SamplerState.MaxAnisotropy\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_UINT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_SAMPLER,
        offset: core::mem::offset_of!(d3d10_effect_sampler_desc, desc.MaxAnisotropy) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"SamplerState.ComparisonFunc\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_INT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_SAMPLER,
        offset: core::mem::offset_of!(d3d10_effect_sampler_desc, desc.ComparisonFunc) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"SamplerState.BorderColor\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_FLOAT,
        size: 4 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_SAMPLER,
        offset: core::mem::offset_of!(d3d10_effect_sampler_desc, desc.BorderColor) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"SamplerState.MinLOD\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_FLOAT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_SAMPLER,
        offset: core::mem::offset_of!(d3d10_effect_sampler_desc, desc.MinLOD) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"SamplerState.MaxLOD\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_FLOAT,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_SAMPLER,
        offset: core::mem::offset_of!(d3d10_effect_sampler_desc, desc.MaxLOD) as LONG,
        index_offset: 0,
    },
    d3d10_effect_state_property_info {
        name: b"SamplerState.Texture\0" as *const u8 as *const ::core::ffi::c_char,
        type_: D3D10_SVT_TEXTURE,
        size: 1 as UINT,
        count: 1 as UINT,
        container_type: D3D10_C_SAMPLER,
        offset: core::mem::offset_of!(d3d10_effect_sampler_desc, texture) as LONG,
        index_offset: 0,
    },
];

static mut default_rasterizer_desc: D3D10_RASTERIZER_DESC = D3D10_RASTERIZER_DESC {
    FillMode: D3D10_FILL_SOLID,
    CullMode: D3D10_CULL_BACK,
    FrontCounterClockwise: (FALSE as i32),
    DepthBias: 0 as INT,
    DepthBiasClamp: 0.0f32,
    SlopeScaledDepthBias: 0.0f32,
    DepthClipEnable: (TRUE as i32),
    ScissorEnable: (FALSE as i32),
    MultisampleEnable: (FALSE as i32),
    AntialiasedLineEnable: (FALSE as i32),
};

static mut default_depth_stencil_desc: D3D10_DEPTH_STENCIL_DESC = D3D10_DEPTH_STENCIL_DESC {
    DepthEnable: (TRUE as i32),
    DepthWriteMask: D3D10_DEPTH_WRITE_MASK_ALL,
    DepthFunc: D3D10_COMPARISON_LESS,
    StencilEnable: (FALSE as i32),
    StencilReadMask: D3D10_DEFAULT_STENCIL_READ_MASK as UINT8,
    StencilWriteMask: D3D10_DEFAULT_STENCIL_WRITE_MASK as UINT8,
    FrontFace: D3D10_DEPTH_STENCILOP_DESC {
        StencilFailOp: D3D10_STENCIL_OP_KEEP,
        StencilDepthFailOp: D3D10_STENCIL_OP_KEEP,
        StencilPassOp: D3D10_STENCIL_OP_KEEP,
        StencilFunc: D3D10_COMPARISON_ALWAYS,
    },
    BackFace: D3D10_DEPTH_STENCILOP_DESC {
        StencilFailOp: D3D10_STENCIL_OP_KEEP,
        StencilDepthFailOp: D3D10_STENCIL_OP_KEEP,
        StencilPassOp: D3D10_STENCIL_OP_KEEP,
        StencilFunc: D3D10_COMPARISON_ALWAYS,
    },
};

static mut default_blend_desc: D3D10_BLEND_DESC = D3D10_BLEND_DESC {
    AlphaToCoverageEnable: (FALSE as i32),
    BlendEnable: [(FALSE as i32), (FALSE as i32), (FALSE as i32), (FALSE as i32), (FALSE as i32), (FALSE as i32), (FALSE as i32), (FALSE as i32)],
    SrcBlend: D3D10_BLEND_SRC_ALPHA,
    DestBlend: D3D10_BLEND_INV_SRC_ALPHA,
    BlendOp: D3D10_BLEND_OP_ADD,
    SrcBlendAlpha: D3D10_BLEND_SRC_ALPHA,
    DestBlendAlpha: D3D10_BLEND_INV_SRC_ALPHA,
    BlendOpAlpha: D3D10_BLEND_OP_ADD,
    RenderTargetWriteMask: [
        0xf as ::core::ffi::c_int as UINT8,
        0xf as ::core::ffi::c_int as UINT8,
        0xf as ::core::ffi::c_int as UINT8,
        0xf as ::core::ffi::c_int as UINT8,
        0xf as ::core::ffi::c_int as UINT8,
        0xf as ::core::ffi::c_int as UINT8,
        0xf as ::core::ffi::c_int as UINT8,
        0xf as ::core::ffi::c_int as UINT8,
    ],
};

static mut default_sampler_desc: D3D10_SAMPLER_DESC = D3D10_SAMPLER_DESC {
    Filter: D3D10_FILTER_MIN_MAG_MIP_POINT,
    AddressU: D3D10_TEXTURE_ADDRESS_WRAP,
    AddressV: D3D10_TEXTURE_ADDRESS_WRAP,
    AddressW: D3D10_TEXTURE_ADDRESS_WRAP,
    MipLODBias: 0.0f32,
    MaxAnisotropy: 16 as UINT,
    ComparisonFunc: D3D10_COMPARISON_NEVER,
    BorderColor: [0.0f32, 0.0f32, 0.0f32, 0.0f32],
    MinLOD: 0.0f32,
    MaxLOD: FLT_MAX,
};

static mut d3d10_effect_state_storage_info: [d3d10_effect_state_storage_info; 4] = unsafe {
    [
        d3d10_effect_state_storage_info {
            id: D3D10_SVT_RASTERIZER,
            size: ::core::mem::size_of::<D3D10_RASTERIZER_DESC>() as SIZE_T,
            default_state: &raw const default_rasterizer_desc as *const ::core::ffi::c_void,
        },
        d3d10_effect_state_storage_info {
            id: D3D10_SVT_DEPTHSTENCIL,
            size: ::core::mem::size_of::<D3D10_DEPTH_STENCIL_DESC>() as SIZE_T,
            default_state: &raw const default_depth_stencil_desc as *const ::core::ffi::c_void,
        },
        d3d10_effect_state_storage_info {
            id: D3D10_SVT_BLEND,
            size: ::core::mem::size_of::<D3D10_BLEND_DESC>() as SIZE_T,
            default_state: &raw const default_blend_desc as *const ::core::ffi::c_void,
        },
        d3d10_effect_state_storage_info {
            id: D3D10_SVT_SAMPLER,
            size: ::core::mem::size_of::<D3D10_SAMPLER_DESC>() as SIZE_T,
            default_state: &raw const default_sampler_desc as *const ::core::ffi::c_void,
        },
    ]
};

pub const TAG_FX10: u32 = 0x30315846;
pub const TAG_FXLC: u32 = 0x434C5846;
pub const TAG_CLI4: u32 = 0x34494C43;
pub const TAG_CTAB: u32 = 0x42415443;

pub type d3d10_effect_container_type = i32;
pub const D3D10_C_NONE: d3d10_effect_container_type = 0;
pub const D3D10_C_PASS: d3d10_effect_container_type = 1;
pub const D3D10_C_RASTERIZER: d3d10_effect_container_type = 2;
pub const D3D10_C_DEPTHSTENCIL: d3d10_effect_container_type = 3;
pub const D3D10_C_BLEND: d3d10_effect_container_type = 4;
pub const D3D10_C_SAMPLER: d3d10_effect_container_type = 5;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct preshader_instr {
    pub _bitfield_1: u32,
}
impl preshader_instr {
    #[inline]
    pub fn comp_count(&self) -> u32 {
        (self._bitfield_1 >> 0) & 0xffff
    }
    #[inline]
    pub fn set_comp_count(&mut self, val: u32) {
        self._bitfield_1 = (self._bitfield_1 & !(0xffff << 0)) | (((val as u32) & 0xffff) << 0);
    }
    #[inline]
    pub fn opcode(&self) -> u32 {
        (self._bitfield_1 >> 20) & 0x7ff
    }
    #[inline]
    pub fn set_opcode(&mut self, val: u32) {
        self._bitfield_1 = (self._bitfield_1 & !(0x7ff << 20)) | (((val as u32) & 0x7ff) << 20);
    }
    #[inline]
    pub fn scalar(&self) -> u32 {
        (self._bitfield_1 >> 31) & 0x1
    }
    #[inline]
    pub fn set_scalar(&mut self, val: u32) {
        self._bitfield_1 = (self._bitfield_1 & !(0x1 << 31)) | (((val as u32) & 0x1) << 31);
    }
}

pub type pres_op_func = Option<
    unsafe extern "C" fn(args: *mut *mut f32, n: u32, instr: *const preshader_instr),
>;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct preshader_op_info {
    pub opcode: i32,
    pub name: [i8; 16],
    pub func: pres_op_func,
}
pub type PPRESHADER_OP_INFO = *mut preshader_op_info;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3d10_ctab_var {
    pub v: *mut d3d10_effect_variable,
    pub offset: u32,
    pub length: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union d3d10_reg_table__bindgen_ty_1 {
    pub f: *mut f32,
    pub dword: *mut DWORD,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3d10_reg_table {
    pub __bindgen_anon_1: d3d10_reg_table__bindgen_ty_1,
    pub count: u32,
}

pub const D3D10_REG_TABLE_CONSTANTS: i32 = 1;
pub const D3D10_REG_TABLE_CB: i32 = 2;
pub const D3D10_REG_TABLE_RESULT: i32 = 4;
pub const D3D10_REG_TABLE_TEMP: i32 = 7;
pub const D3D10_REG_TABLE_COUNT: i32 = 8;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3d10_effect_preshader {
    pub reg_tables: [d3d10_reg_table; 8],
    pub code: *mut ID3D10Blob,
    pub vars: *mut d3d10_ctab_var,
    pub vars_count: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3d10_preshader_parse_context {
    pub preshader: *mut d3d10_effect_preshader,
    pub effect: *mut d3d10_effect,
    pub table_sizes: [u32; 8],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3d10_effect_prop_dependency_var {
    pub v: *mut d3d10_effect_variable,
    pub offset: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3d10_effect_prop_dependency_index_expr {
    pub v: *mut d3d10_effect_variable,
    pub index: d3d10_effect_preshader,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3d10_effect_prop_dependency_value_expr {
    pub value: d3d10_effect_preshader,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union d3d10_effect_prop_dependency__bindgen_ty_1 {
    pub var: d3d10_effect_prop_dependency_var,
    pub index_expr: d3d10_effect_prop_dependency_index_expr,
    pub value_expr: d3d10_effect_prop_dependency_value_expr,}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3d10_effect_prop_dependency {
    pub id: u32,
    pub idx: u32,
    pub operation: u32,
    pub __bindgen_anon_1: d3d10_effect_prop_dependency__bindgen_ty_1,
}

#[repr(C)]
pub struct d3d10_effect_state_property_info {
    pub name: *const i8,
    pub type_: D3D_SHADER_VARIABLE_TYPE,
    pub size: UINT,
    pub count: UINT,
    pub container_type: d3d10_effect_container_type,
    pub offset: LONG,
    pub index_offset: LONG,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct d3d10_effect_so_decl {
    pub entries: *mut D3D10_SO_DECLARATION_ENTRY,
    pub capacity: SIZE_T,
    pub count: SIZE_T,
    pub stride: u32,
    pub decl: *mut i8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct numeric_type {
    pub _bitfield_1: u32,
}
impl numeric_type {
    #[inline]
    pub fn type_class(&self) -> u32 {
        (self._bitfield_1 >> 0) & 0x7
    }
    #[inline]
    pub fn set_type_class(&mut self, val: u32) {
        self._bitfield_1 = (self._bitfield_1 & !(0x7 << 0)) | (((val as u32) & 0x7) << 0);
    }
    #[inline]
    pub fn base_type(&self) -> u32 {
        (self._bitfield_1 >> 3) & 0x1f
    }
    #[inline]
    pub fn set_base_type(&mut self, val: u32) {
        self._bitfield_1 = (self._bitfield_1 & !(0x1f << 3)) | (((val as u32) & 0x1f) << 3);
    }
    #[inline]
    pub fn rows(&self) -> u32 {
        (self._bitfield_1 >> 8) & 0x7
    }
    #[inline]
    pub fn set_rows(&mut self, val: u32) {
        self._bitfield_1 = (self._bitfield_1 & !(0x7 << 8)) | (((val as u32) & 0x7) << 8);
    }
    #[inline]
    pub fn columns(&self) -> u32 {
        (self._bitfield_1 >> 11) & 0x7
    }
    #[inline]
    pub fn set_columns(&mut self, val: u32) {
        self._bitfield_1 = (self._bitfield_1 & !(0x7 << 11)) | (((val as u32) & 0x7) << 11);
    }
    #[inline]
    pub fn column_major(&self) -> u32 {
        (self._bitfield_1 >> 14) & 0x1
    }
    #[inline]
    pub fn set_column_major(&mut self, val: u32) {
        self._bitfield_1 = (self._bitfield_1 & !(0x1 << 14)) | (((val as u32) & 0x1) << 14);
    }
    #[inline]
    pub fn unknown(&self) -> u32 {
        (self._bitfield_1 >> 15) & 0x1ffff
    }
    #[inline]
    pub fn set_unknown(&mut self, val: u32) {
        self._bitfield_1 = (self._bitfield_1 & !(0x1ffff << 15)) | (((val as u32) & 0x1ffff) << 15);
    }
}
unsafe extern "C" fn impl_from_ID3D10EffectPool(iface: *mut ID3D10EffectPool) -> *mut d3d10_effect {
    CONTAINING_RECORD!(iface, d3d10_effect, ID3D10EffectPool_iface)
}
unsafe extern "C" fn unsafe_impl_from_ID3D10EffectPool(iface: *mut ID3D10EffectPool) -> *mut d3d10_effect {
    if iface.is_null() || (*iface).lpVtbl != &raw const d3d10_effect_pool_vtbl {
        return core::ptr::null_mut();
    }
    CONTAINING_RECORD!(iface, d3d10_effect, ID3D10EffectPool_iface)
}
unsafe extern "C" fn impl_from_ID3D10EffectVariable(iface: *mut ID3D10EffectVariable) -> *mut d3d10_effect_variable {
    CONTAINING_RECORD!(iface, d3d10_effect_variable, ID3D10EffectVariable_iface)
}
unsafe extern "C" fn impl_from_ID3D10EffectShaderVariable(iface: *mut ID3D10EffectShaderVariable) -> *mut d3d10_effect_variable {
    CONTAINING_RECORD!(iface, d3d10_effect_variable, ID3D10EffectVariable_iface)
}
unsafe extern "C" fn d3d10_array_get_element(v: *mut d3d10_effect_variable, index: core::ffi::c_uint) -> *mut d3d10_effect_variable {
    if (*(*v).type_).element_count == 0 {
        return v;
    }
    return (*v).elements.add(index as usize);
}
unsafe extern "C" fn d3d10_get_state_variable(mut v: *mut d3d10_effect_variable, index: core::ffi::c_uint, array: *const d3d10_effect_var_array) -> *mut d3d10_effect_variable {
    v = d3d10_array_get_element(v, 0);

    if (*v).u.state.index.wrapping_add(index) >= (*array).count {
        WARN!(b"Invalid index %u.\n\0".as_ptr() as PCHAR, index);
        return core::ptr::null_mut();
    }

    return *(*array).v.offset((*v).u.state.index.wrapping_add(index) as isize);
}
unsafe extern "C" fn get_var_container_type(v: *const d3d10_effect_variable) -> d3d10_effect_container_type {
    match (*(*v).type_).basetype as core::ffi::c_uint {
        D3D10_SVT_DEPTHSTENCIL => return D3D10_C_DEPTHSTENCIL,
        D3D10_SVT_BLEND => return D3D10_C_BLEND,
        D3D10_SVT_RASTERIZER => return D3D10_C_RASTERIZER,
        D3D10_SVT_SAMPLER => return D3D10_C_SAMPLER,
        _ => return D3D10_C_NONE,
    }
}
unsafe extern "C" fn pres_mov(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.offset(1 as isize);
    let mut i: u32;

    i = 0;
    while i < (*instr).comp_count() {
        *retval.offset(i as isize) = *(*args.offset(0 as isize)).offset(i as isize);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_neg(args: *mut *mut f32, n: ::core::ffi::c_uint, instr: *const preshader_instr) {
    let mut retval: *mut f32 = *args.offset(1 as isize);
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*instr).comp_count() {
        *retval.offset(i as isize) = -*(*args.offset(0 as isize)).offset(i as isize);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_rcp(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add(1 as usize);
    let mut i: u32 = 0;
    while i < (*instr).comp_count() {
        *retval.add(i as usize) = 1.0f32 / *(*args.add(0 as usize)).add(i as usize);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_frc(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add(1 as usize);
    let mut i: u32;
    i = 0 as u32;
    while i < (*instr).comp_count() as u32 {
        let src2: *mut f32 = *args.add(0 as usize);
        let src3: *mut f32 = *args.add(0 as usize);
        *retval.add(i as usize) = ((*src2.add(i as usize)) as f64
            - floor((*src3.add(i as usize)) as f64)) as f32;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_exp(args: *mut *mut f32, n: core::ffi::c_uint, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.offset(1 as isize);
    let mut i: core::ffi::c_uint = 0;
    i = 0 as core::ffi::c_uint;
    while i < (*instr).comp_count() {
        *retval.offset(i as isize) = exp2f(*(*args.offset(0 as isize)).offset(i as isize));
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_log(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.offset(1 as isize);
    let mut i: u32;
    i = 0 as u32;
    while i < (*instr).comp_count() {
        *retval.offset(i as isize) = if *(*args.offset(0 as isize)).offset(i as isize) == 0.0f32 {
            0.0f32
        } else {
            log2f(fabsf(
                *(*args.offset(0 as isize)).offset(i as isize),
            ))
        };
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_rsq(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add(1);
    let mut i: u32;

    i = 0;
    while i < (*instr).comp_count() {
        *retval.add(i as usize) = 1.0f32 / sqrtf(*(*args.add(0)).add(i as usize));
        i += 1;
    }
}
unsafe extern "C" fn pres_sin(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.offset(1 as isize);
    let mut i: u32 = 0 as u32;
    while i < (*instr).comp_count() {
        *retval.offset(i as isize) = sin(*(*args.offset(0 as isize)).offset(i as isize) as f64) as f32;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_cos(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.offset(1 as isize);
    let mut i: u32;

    i = 0;
    while i < (*instr).comp_count() {
        *retval.offset(i as isize) = cos(
            *(*args.offset(0 as isize)).offset(i as isize) as f64,
        ) as f32;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_asin(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add(1);
    let mut i: u32;
    i = 0;
    while i < (*instr).comp_count() {
        *retval.add(i as usize) = asinf(*(*args.add(0)).add(i as usize));
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_acos(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add(1);
    let mut i: u32;
    i = 0;
    while i < (*instr).comp_count() {
        *retval.add(i as usize) = acosf(*(*args.add(0)).add(i as usize));
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_atan(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add(1);
    let mut i: u32;
    i = 0;
    while i < (*instr).comp_count() {
        *retval.add(i as usize) = atanf(*(*args.add(0)).add(i as usize));
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_sqrt(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add(1);
    let mut i: u32 = 0;
    while i < (*instr).comp_count() {
        *retval.add(i as usize) = sqrtf(*(*args.add(0)).add(i as usize));
        i += 1;
    }
}
unsafe extern "C" fn pres_ineg(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1 = *args.add(0) as *mut i32;
    let retval = *args.add(1);
    let _ = n;
    let mut i: u32 = 0;
    while i < (*instr).comp_count() {
        let v: i32 = (*arg1.add(i as usize)).wrapping_neg();
        *retval.add(i as usize) = f32::from_bits(v as u32);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_not(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1 = *args.add(0) as *mut i32;
    let retval = *args.add(1);
    let mut i: u32 = 0;
    while i < (*instr).comp_count() {
        let v: i32 = !*arg1.add(0);
        *retval.add(i as usize) = f32::from_bits(v as u32);
        i += 1;
    }
}

unsafe extern "C" fn pres_itof(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add(1);
    let mut i: u32 = 0;
    while i < (*instr).comp_count() {
        *retval.add(i as usize) = *((*args.add(0)).add(i as usize) as *const i32) as f32;
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn pres_utof(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add(1);
    let mut i: u32;
    i = 0;
    while i < (*instr).comp_count() {
        *retval.add(i as usize) = *((*args.add(0)).add(i as usize) as *const u32) as f32;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_ftou(args: *mut *mut core::ffi::c_float, n: core::ffi::c_uint, instr: *const preshader_instr) {
    let retval: *mut core::ffi::c_float = *args.offset(1 as isize);
    let mut i: core::ffi::c_uint = 0;
    while i < (*instr).comp_count() {
        let u: core::ffi::c_uint = *(*args.offset(0 as isize)).offset(i as isize) as core::ffi::c_uint;
        *retval.offset(i as isize) = f32::from_bits(u);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_ftob(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add(1);
    let mut i: u32;
    i = 0;
    while i < (*instr).comp_count() {
        let u: u32 = if *(*args.add(0)).add(i as usize) == 0.0f32 {
            0
        } else {
            !0
        };
        *retval.add(i as usize) = f32::from_bits(u);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_floor(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let value: f32 = floorf(*(*args.add(0)).add(0));
    let retval: *mut f32 = *args.add(1);
    let mut i: u32;

    i = 0;
    while i < (*instr).comp_count() {
        *retval.add(i as usize) = value;
        i += 1;
    }
}
unsafe extern "C" fn pres_ceil(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let value: f32 = ceilf(*(*args.add(0 as usize)).add(0 as usize));
    let retval: *mut f32 = *args.add(1 as usize);
    let mut i: u32 = 0 as u32;

    while i < (*instr).comp_count() {
        *retval.add(i as usize) = value;
        i += 1;
    }
}
unsafe extern "C" fn pres_min(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add((2) as usize);
    let mut i: u32;
    i = (0) as u32;
    while i < (*instr).comp_count() {
        let idx0: u32 = if (*instr).scalar() as u32 != 0 {
            (0) as u32
        } else {
            i
        };
        let a: f32 = *(*args.add((0) as usize)).add(idx0 as usize);
        let b: f32 = *(*args.add((1) as usize)).add(i as usize);
        *retval.add(i as usize) = min!(a, b);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_max(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.offset(2 as isize);
    let mut i: u32;
    i = 0 as u32;
    while i < (*instr).comp_count() as u32 {
        *retval.offset(i as isize) = max!(
            *(*args.offset(0 as isize)).offset(
                if (*instr).scalar() != 0 {
                    0 as isize
                } else {
                    i as isize
                },
            ),
            *(*args.offset(1 as isize)).offset(i as isize),
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_add(args: *mut *mut f32, n: core::ffi::c_uint, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add(2);
    let mut i: core::ffi::c_uint = 0;
    while i < (*instr).comp_count() as core::ffi::c_uint {
        *retval.add(i as usize) = *(*args.add(0)).add(
            (if (*instr).scalar() as core::ffi::c_int != 0 {
                0
            } else {
                i
            }) as usize,
        ) + *(*args.add(1)).add(i as usize);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_mul(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.offset(2 as isize);
    let mut i: u32 = 0;
    while i < (*instr).comp_count() {
        *retval.offset(i as isize) = *(*args.offset(0 as isize)).offset(
            ((if (*instr).scalar() != 0 { 0 } else { i }) as isize),
        ) * *(*args.offset(1 as isize)).offset(i as isize);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_atan2(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add(2);
    let mut i: u32 = 0;
    while i < (*instr).comp_count() {
        *retval.add(i as usize) = atan2f(
            *(*args.add(0)).add(if (*instr).scalar() != 0 { 0 } else { i as usize }),
            *(*args.add(1)).add(i as usize),
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_div(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.offset(2 as isize);
    let mut i: u32 = 0;
    while i < (*instr).comp_count() {
        *retval.offset(i as isize) = *(*args.offset(0 as isize)).offset(
            (if (*instr).scalar() != 0 {
                0
            } else {
                i
            }) as isize,
        ) / *(*args.offset(1 as isize)).offset(i as isize);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_iadd(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1 = *args.offset(0 as isize) as *mut i32;
    let arg2 = *args.offset(1 as isize) as *mut i32;
    let retval = *args.offset(2 as isize);
    let mut i: u32;
    i = 0 as u32;
    while i < (*instr).comp_count() as u32 {
        let v: i32 = (*arg1.offset(
            (if (*instr).scalar() as u32 != 0 {
                0 as u32
            } else {
                i
            }) as isize,
        ))
        .wrapping_add(*arg2.offset(i as isize));
        *retval.offset(i as isize) = core::ptr::read(&v as *const i32 as *const f32);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_imul(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1 = *args.add(0 as usize) as *mut i32;
    let arg2 = *args.add(1 as usize) as *mut i32;
    let retval = *args.add(2 as usize);
    let mut i: u32;

    i = 0 as u32;
    while i < (*instr).comp_count() {
        let mut v: i32 = (*arg1.add(
            (if (*instr).scalar() != 0 {
                0 as u32
            } else {
                i
            }) as usize,
        ))
        .wrapping_mul(*arg2.add(i as usize));
        *retval.add(i as usize) = *(core::ptr::addr_of_mut!(v) as *mut f32);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_bilt(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1 = *args.add(0) as *mut i32;
    let arg2 = *args.add(1) as *mut i32;
    let retval = *args.add(2);
    let mut i: u32;
    i = 0;
    while i < (*instr).comp_count() {
        let mut v: u32 = if *arg1.add(
            (if (*instr).scalar() != 0 {
                0
            } else {
                i
            }) as usize,
        ) < *arg2.add(i as usize)
        {
            !0
        } else {
            0
        };
        *retval.add(i as usize) = *(&mut v as *mut u32 as *mut f32);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_bige(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1: *mut i32 = *args.add(0 as usize) as *mut i32;
    let arg2: *mut i32 = *args.add(1 as usize) as *mut i32;
    let retval: *mut f32 = *args.add(2 as usize);
    let mut i: u32 = 0 as u32;
    while i < (*instr).comp_count() as u32 {
        let idx: usize = if (*instr).scalar() as u32 != 0 {
            0 as usize
        } else {
            i as usize
        };
        let v: u32 = if *arg1.add(idx) >= *arg2.add(i as usize) {
            !(0 as u32)
        } else {
            0 as u32
        };
        *retval.add(i as usize) = f32::from_bits(v);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_bieq(args: *mut *mut f32, n: ::core::ffi::c_uint, instr: *const preshader_instr) {
    let arg1 = *args.offset(0 as isize) as *mut i32;
    let arg2 = *args.offset(1 as isize) as *mut i32;
    let retval = *args.offset(2 as isize);
    let mut i: u32 = 0;
    while i < (*instr).comp_count() {
        let v: u32 = if *arg1.offset((if ((*instr).scalar() as ::core::ffi::c_int) != 0 { 0 } else { i }) as isize) == *arg2.offset(i as isize) {
            !(0 as u32)
        } else {
            0 as u32
        };
        *retval.offset(i as isize) = *(&raw const v as *const f32);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_bine(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1 = *args.add(0 as usize) as *mut i32;
    let arg2 = *args.add(1 as usize) as *mut i32;
    let retval = *args.add(2 as usize);
    let mut i: u32;

    i = 0 as u32;
    while i < (*instr).comp_count() as u32 {
        let v: u32 = if *arg1.add(
            (if (*instr).scalar() != 0 {
                0 as u32
            } else {
                i
            }) as usize,
        ) != *arg2.add(i as usize)
        {
            !(0 as u32)
        } else {
            0 as u32
        };
        *retval.add(i as usize) = f32::from_bits(v);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_buge(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1 = *args.add(0 as usize) as *mut u32;
    let arg2 = *args.add(1 as usize) as *mut u32;
    let retval = *args.add(2 as usize);
    let mut i: u32;

    i = 0;
    while i < (*instr).comp_count() {
        let v: u32 = if *arg1.add((if (*instr).scalar() != 0 { 0 } else { i }) as usize)
            >= *arg2.add(i as usize)
        {
            !0
        } else {
            0
        };
        *retval.add(i as usize) = f32::from_bits(v);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_bult(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1: *mut u32 = *args.offset(0 as isize) as *mut u32;
    let arg2: *mut u32 = *args.offset(1 as isize) as *mut u32;
    let retval: *mut f32 = *args.offset(2 as isize);
    let mut i: u32;

    i = 0;
    while i < (*instr).comp_count() {
        let mut v: u32 = if *arg1.offset(
            (if (*instr).scalar() != 0 {
                0
            } else {
                i
            }) as isize,
        ) < *arg2.offset(i as isize)
        {
            !0
        } else {
            0
        };
        *retval.offset(i as isize) = *(core::ptr::addr_of_mut!(v) as *mut f32);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_udiv(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1: *mut u32 = *args.offset(0 as isize) as *mut u32;
    let arg2: *mut u32 = *args.offset(1 as isize) as *mut u32;
    let retval: *mut f32 = *args.offset(2 as isize);
    let mut i: u32;

    i = 0;
    while i < (*instr).comp_count() {
        let v: u32 = if *arg2.offset(i as isize) != 0 {
            (*arg1.offset(
                (if (*instr).scalar() != 0 {
                    0
                } else {
                    i
                }) as isize,
            ))
            .wrapping_div(*arg2.offset(i as isize))
        } else {
            UINT_MAX
        };
        *retval.offset(i as isize) = f32::from_bits(v);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_imin(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1 = *args.add(0 as usize) as *mut i32;
    let arg2 = *args.add(1 as usize) as *mut i32;
    let retval = *args.add(2 as usize);
    let mut i: u32 = 0 as u32;
    while i < (*instr).comp_count() as u32 {
        let v: i32 = min!(
            *arg1.add(if (*instr).scalar() != 0 {
                0 as usize
            } else {
                i as usize
            }),
            *arg2.add(i as usize),
        );
        *retval.add(i as usize) = *(core::ptr::addr_of!(v) as *const f32);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_imax(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1 = *args.offset(0 as isize) as *mut i32;
    let arg2 = *args.offset(1 as isize) as *mut i32;
    let retval = *args.offset(2 as isize);
    let mut i: u32 = 0;
    while i < (*instr).comp_count() as u32 {
        let mut v: i32 = max!(
            *arg1.offset((if (*instr).scalar() as i32 != 0 { 0 } else { i }) as isize),
            *arg2.offset(i as isize),
        );
        *retval.offset(i as isize) = *(&raw mut v as *mut f32);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_umin(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let mut arg1: *mut u32 = *args.offset(0 as isize) as *mut u32;
    let mut arg2: *mut u32 = *args.offset(1 as isize) as *mut u32;
    let mut retval: *mut f32 = *args.offset(2 as isize);
    let mut i: u32;

    i = 0;
    while i < (*instr).comp_count() {
        let idx: u32 = if (*instr).scalar() != 0 {
            0
        } else {
            i
        };
        let mut v: u32 = min!(*arg1.offset(idx as isize), *arg2.offset(i as isize));
        *retval.offset(i as isize) = *core::ptr::addr_of_mut!(v).cast::<f32>();
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_umax(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1: *mut u32 = *args.offset(0 as isize) as *mut u32;
    let arg2: *mut u32 = *args.offset(1 as isize) as *mut u32;
    let retval: *mut f32 = *args.offset(2 as isize);
    let mut i: u32;

    i = 0;
    while i < (*instr).comp_count() {
        let idx: u32 = if (*instr).scalar() != 0 { 0 } else { i };
        let v: u32 = max!(*arg1.offset(idx as isize), *arg2.offset(i as isize));
        *retval.offset(i as isize) = core::ptr::read(&v as *const u32 as *const f32);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_and(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1 = *args.add(0) as *mut u32;
    let arg2 = *args.add(1) as *mut u32;
    let retval = *args.add(2);
    let mut i: u32 = 0;
    while i < (*instr).comp_count() {
        let v: u32 = *arg1.add(if (*instr).scalar() != 0 { 0 } else { i as usize }) & *arg2.add(i as usize);
        *retval.add(i as usize) = f32::from_bits(v);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_or(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1 = *args.add(0) as *mut u32;
    let arg2 = *args.add(1) as *mut u32;
    let retval = *args.add(2);
    let mut i: u32 = 0;
    while i < (*instr).comp_count() {
        let v: u32 = *arg1.add(0) | *arg2.add(0);
        *retval.add(i as usize) = f32::from_bits(v);
        i += 1;
    }
}
unsafe extern "C" fn pres_xor(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1: *mut u32 = *args.add(0 as usize) as *mut u32;
    let arg2: *mut u32 = *args.add(1 as usize) as *mut u32;
    let retval: *mut f32 = *args.add(2 as usize);
    let mut i: u32;

    i = 0 as u32;
    while i < (*instr).comp_count() {
        let v: u32 = *arg1.add(
            if (*instr).scalar() != 0 {
                0 as usize
            } else {
                i as usize
            },
        ) ^ *arg2.add(i as usize);
        *retval.add(i as usize) = f32::from_bits(v);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_ishl(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1 = *args.add(0) as *mut i32;
    let arg2 = *args.add(1) as *mut i32;
    let retval = *args.add(2);
    let mut i: u32 = 0;
    while i < (*instr).comp_count() {
        let src = if (*instr).scalar() != 0 { 0 } else { i };
        let amt = (*arg2.add(i as usize)) % 32;
        let v: u32 = ((*arg1.add(src as usize)) as u32).wrapping_shl(amt as u32);
        *retval.add(i as usize) = f32::from_bits(v);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_ishr(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1 = *args.add(0) as *mut i32;
    let arg2 = *args.add(1) as *mut i32;
    let retval = *args.add(2);
    let mut i: u32;

    i = 0;
    while i < (*instr).comp_count() {
        let idx = if (*instr).scalar() != 0 {
            0
        } else {
            i as usize
        };
        let v: u32 = (*arg1.add(idx)).wrapping_shr(((*arg2.add(i as usize)) % 32) as u32) as u32;
        *retval.add(i as usize) = f32::from_bits(v);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_ushr(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1: *mut u32 = *args.add(0 as usize) as *mut u32;
    let arg2: *mut u32 = *args.add(1 as usize) as *mut u32;
    let retval: *mut f32 = *args.add(2 as usize);
    let mut i: u32;

    i = 0;
    while i < (*instr).comp_count() {
        let idx: u32 = if (*instr).scalar() != 0 {
            0
        } else {
            i
        };
        let v: u32 = *arg1.add(idx as usize) >> ((*arg2.add(i as usize)) % 32);
        *retval.add(i as usize) = f32::from_bits(v);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_movc(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let arg1: *mut f32 = *args.add(0);
    let arg2: *mut f32 = *args.add(1);
    let arg3: *mut f32 = *args.add(2);
    let retval: *mut f32 = *args.add(3);
    let mut i: u32;

    i = 0;
    while i < (*instr).comp_count() {
        *retval.add(i as usize) = if *arg1.add(i as usize) != 0.0 {
            *arg2.add(i as usize)
        } else {
            *arg3.add(i as usize)
        };
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_dot(args: *mut *mut f32, n: u32, instr: *const preshader_instr) {
    let retval: *mut f32 = *args.add(2 as usize);
    let mut i: u32 = 0;
    *retval = 0.0f32;
    while i < (*instr).comp_count() {
        *retval += *(*args.add(0 as usize)).add(
            (if (*instr).scalar() as i32 != 0 {
                0
            } else {
                i
            }) as usize,
        ) * *(*args.add(1 as usize)).add(i as usize);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn pres_dotswiz(args: *mut *mut f32, mut n: u32, instr: *const preshader_instr) {
    n = n.wrapping_sub(1);
    let retval: *mut f32 = *args.add(n as usize);
    let mut i: u32 = 0;
    *retval = 0.0f32;
    if n != 6 && n != 8 && (*instr).comp_count() as u32 == 1 {
        WINE_WARN!("Unexpected argument count %u, or component count %u.\n", n, (*instr).comp_count() as i32);
        return;
    }
    i = 0;
    while i < n / 2 {
        *retval += *(*args.add(i as usize)).add(0 as usize)
            * *(*args.add((i + n / 2) as usize)).add(0 as usize);
        i += 1;
    }
}

unsafe extern "C" fn preshader_op_compare(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> core::ffi::c_int {
    let opcode: core::ffi::c_int = *(a as *const core::ffi::c_int);
    let op_info: *const preshader_op_info = b as *const preshader_op_info;
    opcode - (*op_info).opcode
}
unsafe extern "C" fn d3d10_effect_get_op_info(opcode: core::ffi::c_int) -> *const preshader_op_info {
    let mut opcode = opcode;
    return bsearch(
        &raw mut opcode as *const core::ffi::c_void,
        &raw const preshader_ops as *const preshader_op_info as *const core::ffi::c_void,
        (ARRAY_SIZE!(preshader_ops)) as _,
        core::mem::size_of::<preshader_op_info>(),
        Some(preshader_op_compare as unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> core::ffi::c_int),
    ) as *const preshader_op_info;
}
unsafe extern "C" fn d3d10_reg_table_allocate(table: *mut d3d10_reg_table, count: ::core::ffi::c_uint) -> HRESULT {
    (*table).__bindgen_anon_1.f = calloc(
        (count as usize) as _,
        (core::mem::size_of::<f32>()) as _,
    ) as *mut f32;
    if (*table).__bindgen_anon_1.f.is_null() {
        return E_OUTOFMEMORY;
    }
    (*table).count = count;
    return S_OK;
}
unsafe extern "C" fn d3d10_effect_preshader_clear(p: *mut d3d10_effect_preshader) {
    let mut i: core::ffi::c_uint = 0;
    while (i as usize) < ARRAY_SIZE!((*p).reg_tables) as usize {
        free((*p).reg_tables[i as usize].__bindgen_anon_1.f as *mut core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    if !(*p).code.is_null() {
        ID3D10Blob_Release((*p).code);
    }
    free((*p).vars as *mut core::ffi::c_void);
    memset(
        p as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<d3d10_effect_preshader>() as usize,
    );
}
unsafe extern "C" fn d3d10_effect_preshader_get_reg_ptr(p: *const d3d10_effect_preshader, regt: d3d10_reg_table_type, offset: ::core::ffi::c_uint) -> *mut ::core::ffi::c_float {
    match (regt) as i32 {
        D3D10_REG_TABLE_CONSTANTS | D3D10_REG_TABLE_CB | D3D10_REG_TABLE_RESULT | D3D10_REG_TABLE_TEMP => {
            (*p).reg_tables[regt as usize].__bindgen_anon_1.f.offset(offset as isize)
        }
        _ => core::ptr::null_mut(),
    }
}
unsafe extern "C" fn d3d10_effect_preshader_eval(p: *mut d3d10_effect_preshader) -> HRESULT {
    let mut i: u32 = 0;
    let mut j: u32 = 0;
    let mut regt: u32 = 0;
    let mut offset: u32 = 0;
    let mut instr_count: u32 = 0;
    let mut arg_count: u32 = 0;
    let mut ip: *const DWORD = ID3D10Blob_GetBufferPointer((*p).code) as *const DWORD;
    let mut ins: preshader_instr = core::mem::zeroed();
    let mut dst: *mut f32;
    let mut args: [*mut f32; 9] = [core::ptr::null_mut(); 9];

    dst = d3d10_effect_preshader_get_reg_ptr(p, (D3D10_REG_TABLE_RESULT) as d3d10_reg_table_type, 0);
    memset(
        dst as *mut core::ffi::c_void,
        0,
        (core::mem::size_of::<f32>()).wrapping_mul((*p).reg_tables[D3D10_REG_TABLE_RESULT as usize].count as usize),
    );

    /* Update constant buffer */
    dst = d3d10_effect_preshader_get_reg_ptr(p, (D3D10_REG_TABLE_CB) as d3d10_reg_table_type, 0);
    i = 0;
    while i < (*p).vars_count {
        let v: *mut d3d10_ctab_var = (*p).vars.add(i as usize);
        let size: usize;

        /* Constant table variables are allocated at register granularity.
           Corresponding constant buffer variables does not share same alignment,
           overall buffer size alignment to 16 bytes also does not help. */
        size = min!(
            ((*v).length as usize).wrapping_mul(core::mem::size_of::<f32>()),
            (*(*(*v).v).type_).size_unpacked as usize,
        );
        memcpy(
            dst.add((*v).offset as usize) as *mut core::ffi::c_void,
            (*(*(*v).v).buffer).u.buffer.local_buffer.add((*(*v).v).buffer_offset as usize) as *const core::ffi::c_void,
            size,
        );
        i = i.wrapping_add(1);
    }

    instr_count = *ip as u32;
    ip = ip.add(1);

    i = 0;
    while i < instr_count {
        *(core::ptr::addr_of_mut!(ins) as *mut DWORD) = *ip;
        ip = ip.add(1);
        arg_count = (1 as DWORD).wrapping_add(*ip) as u32;
        ip = ip.add(1);

        if arg_count > ARRAY_SIZE!(args) {
            return E_FAIL;
        }

        /* Arguments are followed by the return value. */
        j = 0;
        while j < arg_count {
            ip = ip.add(1); /* TODO: argument register flags are currently ignored */
            regt = *ip as u32;
            ip = ip.add(1);
            offset = *ip as u32;
            ip = ip.add(1);

            args[j as usize] = d3d10_effect_preshader_get_reg_ptr(p, regt as d3d10_reg_table_type, offset);
            j = j.wrapping_add(1);
        }

        (*d3d10_effect_get_op_info(ins.opcode() as core::ffi::c_int))
            .func
            .unwrap_unchecked()(
            args.as_mut_ptr() as *mut *mut f32,
            arg_count,
            core::ptr::addr_of_mut!(ins),
        );
        i = i.wrapping_add(1);
    }

    S_OK
}
unsafe extern "C" fn d3d10_effect_clear_prop_dependencies(d: *mut d3d10_effect_prop_dependencies) {
    let mut i: ::core::ffi::c_uint = 0;
    while (i as SIZE_T) < (*d).count {
        let dep: *mut d3d10_effect_prop_dependency = ((*d).entries.offset(i as isize)).cast();
        match (*dep).operation {
            D3D10_EOO_INDEX_EXPRESSION => {
                d3d10_effect_preshader_clear(&raw mut (*dep).__bindgen_anon_1.index_expr.index);
            }
            D3D10_EOO_VALUE_EXPRESSION => {
                d3d10_effect_preshader_clear(&raw mut (*dep).__bindgen_anon_1.value_expr.value);
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    free((*d).entries as *mut ::core::ffi::c_void);
    memset(
        d as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<d3d10_effect_prop_dependencies>() as SIZE_T) as _,
    );
}
unsafe extern "C" fn debug_d3d10_shader_variable_class(c: D3D10_SHADER_VARIABLE_CLASS) -> *const core::ffi::c_char {
    match c {
        D3D10_SVC_SCALAR => return concat!(stringify!(D3D10_SVC_SCALAR), "\0").as_ptr() as *const core::ffi::c_char,
        D3D10_SVC_VECTOR => return concat!(stringify!(D3D10_SVC_VECTOR), "\0").as_ptr() as *const core::ffi::c_char,
        D3D10_SVC_MATRIX_ROWS => return concat!(stringify!(D3D10_SVC_MATRIX_ROWS), "\0").as_ptr() as *const core::ffi::c_char,
        D3D10_SVC_MATRIX_COLUMNS => return concat!(stringify!(D3D10_SVC_MATRIX_COLUMNS), "\0").as_ptr() as *const core::ffi::c_char,
        D3D10_SVC_OBJECT => return concat!(stringify!(D3D10_SVC_OBJECT), "\0").as_ptr() as *const core::ffi::c_char,
        D3D10_SVC_STRUCT => return concat!(stringify!(D3D10_SVC_STRUCT), "\0").as_ptr() as *const core::ffi::c_char,
        _ => {
            WINE_FIXME!("Unrecognised D3D10_SHADER_VARIABLE_CLASS %#x.\n", c as core::ffi::c_uint);
            return b"unrecognised\0" as *const u8 as *const core::ffi::c_char;
        }
    }
}
unsafe extern "C" fn debug_d3d10_shader_variable_type(t: D3D10_SHADER_VARIABLE_TYPE) -> *const ::core::ffi::c_char {
    match t {
        D3D10_SVT_VOID => return concat!(stringify!(D3D10_SVT_VOID), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_BOOL => return concat!(stringify!(D3D10_SVT_BOOL), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_INT => return concat!(stringify!(D3D10_SVT_INT), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_FLOAT => return concat!(stringify!(D3D10_SVT_FLOAT), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_STRING => return concat!(stringify!(D3D10_SVT_STRING), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_TEXTURE => return concat!(stringify!(D3D10_SVT_TEXTURE), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_TEXTURE1D => return concat!(stringify!(D3D10_SVT_TEXTURE1D), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_TEXTURE2D => return concat!(stringify!(D3D10_SVT_TEXTURE2D), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_TEXTURE3D => return concat!(stringify!(D3D10_SVT_TEXTURE3D), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_TEXTURECUBE => return concat!(stringify!(D3D10_SVT_TEXTURECUBE), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_SAMPLER => return concat!(stringify!(D3D10_SVT_SAMPLER), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_PIXELSHADER => return concat!(stringify!(D3D10_SVT_PIXELSHADER), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_VERTEXSHADER => return concat!(stringify!(D3D10_SVT_VERTEXSHADER), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_UINT => return concat!(stringify!(D3D10_SVT_UINT), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_UINT8 => return concat!(stringify!(D3D10_SVT_UINT8), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_GEOMETRYSHADER => return concat!(stringify!(D3D10_SVT_GEOMETRYSHADER), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_RASTERIZER => return concat!(stringify!(D3D10_SVT_RASTERIZER), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_DEPTHSTENCIL => return concat!(stringify!(D3D10_SVT_DEPTHSTENCIL), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_BLEND => return concat!(stringify!(D3D10_SVT_BLEND), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_BUFFER => return concat!(stringify!(D3D10_SVT_BUFFER), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_CBUFFER => return concat!(stringify!(D3D10_SVT_CBUFFER), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_TBUFFER => return concat!(stringify!(D3D10_SVT_TBUFFER), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_TEXTURE1DARRAY => return concat!(stringify!(D3D10_SVT_TEXTURE1DARRAY), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_TEXTURE2DARRAY => return concat!(stringify!(D3D10_SVT_TEXTURE2DARRAY), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_RENDERTARGETVIEW => return concat!(stringify!(D3D10_SVT_RENDERTARGETVIEW), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_DEPTHSTENCILVIEW => return concat!(stringify!(D3D10_SVT_DEPTHSTENCILVIEW), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_TEXTURE2DMS => return concat!(stringify!(D3D10_SVT_TEXTURE2DMS), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_TEXTURE2DMSARRAY => return concat!(stringify!(D3D10_SVT_TEXTURE2DMSARRAY), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3D10_SVT_TEXTURECUBEARRAY => return concat!(stringify!(D3D10_SVT_TEXTURECUBEARRAY), "\0").as_ptr() as *const ::core::ffi::c_char,
        _ => {
            WINE_FIXME!("Unrecognised D3D10_SHADER_VARIABLE_TYPE %#x.\n", t as ::core::ffi::c_uint);
            return b"unrecognised\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
}
unsafe extern "C" fn d3d10_effect_variable_get_raw_value(
    mut v: *mut d3d10_effect_variable,
    mut data: *mut ::core::ffi::c_void,
    mut offset: ::core::ffi::c_uint,
    mut count: ::core::ffi::c_uint,
) -> HRESULT {
    let mut is_buffer: BOOL = 0;
    is_buffer = (((*(*v).type_).basetype as ::core::ffi::c_uint == D3D10_SVT_CBUFFER as ::core::ffi::c_uint)
        || ((*(*v).type_).basetype as ::core::ffi::c_uint == D3D10_SVT_TBUFFER as ::core::ffi::c_uint))
        as ::core::ffi::c_int as BOOL;

    if (*(*v).type_).type_class as ::core::ffi::c_uint == D3D10_SVC_OBJECT as ::core::ffi::c_uint
        && is_buffer == 0
    {
        WARN!(
            b"Not supported on object variables of type %s.\n\0".as_ptr() as PCHAR,
            debug_d3d10_shader_variable_type((*(*v).type_).basetype),
        );
        return D3DERR_INVALIDCALL as HRESULT;
    }

    if is_buffer == 0 {
        offset = offset.wrapping_add((*v).buffer_offset as ::core::ffi::c_uint);
        v = (*v).buffer;
    }

    memcpy(
        data,
        (*v).u.buffer.local_buffer.offset(offset as isize) as *const ::core::ffi::c_void,
        count as size_t,
    );

    return S_OK as HRESULT;
}
unsafe extern "C" fn read_float_value(mut value: u32, in_type: D3D_SHADER_VARIABLE_TYPE, out_data: *mut f32, out_idx: u32) -> BOOL {
    match in_type as ::core::ffi::c_uint {
        D3D10_SVT_FLOAT => {
            *out_data.offset(out_idx as isize) = *(&raw mut value as *mut f32);
            return (TRUE) as BOOL;
        }
        D3D10_SVT_INT => {
            *out_data.offset(out_idx as isize) = value as INT as f32;
            return (TRUE) as BOOL;
        }
        D3D10_SVT_UINT => {
            *out_data.offset(out_idx as isize) = value as f32;
            return (TRUE) as BOOL;
        }
        _ => {
            WINE_FIXME!("Unhandled in_type %#x.\n", in_type as ::core::ffi::c_uint);
            return (FALSE) as BOOL;
        }
    }
}
unsafe extern "C" fn read_int32_value(
    value: uint32_t,
    in_type: D3D_SHADER_VARIABLE_TYPE,
    out_data: *mut ::core::ffi::c_int,
    out_idx: ::core::ffi::c_uint,
) -> BOOL {
    match in_type as ::core::ffi::c_uint {
        D3D10_SVT_FLOAT => {
            *out_data.offset(out_idx as isize) = f32::from_bits(value) as ::core::ffi::c_int;
            return (TRUE) as BOOL;
        }
        D3D10_SVT_INT | D3D10_SVT_UINT | D3D10_SVT_BOOL => {
            *out_data.offset(out_idx as isize) = value as ::core::ffi::c_int;
            return (TRUE) as BOOL;
        }
        _ => {
            WINE_FIXME!("Unhandled in_type %#x.\n", in_type as ::core::ffi::c_uint);
            return (FALSE) as BOOL;
        }
    }
}
unsafe extern "C" fn read_int8_value(value: uint32_t, in_type: D3D_SHADER_VARIABLE_TYPE, out_data: *mut INT8, out_idx: ::core::ffi::c_uint) -> BOOL {
    match in_type {
        D3D10_SVT_INT | D3D10_SVT_UINT => {
            *out_data.offset(out_idx as isize) = value as INT8;
            return (TRUE) as BOOL;
        }
        _ => {
            WINE_FIXME!("Unhandled in_type %#x.\n", in_type as ::core::ffi::c_uint);
            return (FALSE) as BOOL;
        }
    }
}
unsafe extern "C" fn d3d10_effect_read_numeric_value(value: uint32_t, in_type: D3D_SHADER_VARIABLE_TYPE, out_type: D3D_SHADER_VARIABLE_TYPE, out_data: *mut ::core::ffi::c_void, out_idx: ::core::ffi::c_uint) -> BOOL {
    match out_type {
        D3D10_SVT_FLOAT => {
            return read_float_value(value, in_type, out_data as *mut f32, out_idx);
        }
        D3D10_SVT_INT | D3D10_SVT_UINT | D3D10_SVT_BOOL => {
            return read_int32_value(value, in_type, out_data as *mut ::core::ffi::c_int, out_idx);
        }
        D3D10_SVT_UINT8 => {
            return read_int8_value(value, in_type, out_data as *mut INT8, out_idx);
        }
        _ => {
            WINE_FIXME!("Unsupported property type %u.\n", out_type as ::core::ffi::c_uint);
            return (FALSE) as BOOL;
        }
    }
}
unsafe extern "C" fn d3d10_effect_update_dependent_props(
    mut deps: *mut d3d10_effect_prop_dependencies,
    mut container: *mut ::core::ffi::c_void,
) {
    let mut property_info: *const d3d10_effect_state_property_info =
        ::core::ptr::null::<d3d10_effect_state_property_info>();
    let mut d: *mut d3d10_effect_prop_dependency =
        ::core::ptr::null_mut::<d3d10_effect_prop_dependency>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0;
    let mut variable_idx: ::core::ffi::c_uint = 0;
    let mut v: *mut d3d10_effect_variable = ::core::ptr::null_mut::<d3d10_effect_variable>();
    let mut table: *mut d3d10_reg_table = ::core::ptr::null_mut::<d3d10_reg_table>();
    let mut dst_index: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    let mut value: uint32_t = 0;
    let mut hr: HRESULT = 0;
    let mut dst: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    i = 0 as ::core::ffi::c_uint;
    while (i as SIZE_T) < (*deps).count {
        d = (*deps).entries.offset(i as isize) as *mut d3d10_effect_prop_dependency;
        property_info = (&raw const property_infos as *const d3d10_effect_state_property_info)
            .offset((*d).id as isize)
            as *const d3d10_effect_state_property_info;
        dst = (container as *mut ::core::ffi::c_char).offset((*property_info).offset as isize)
            as *mut ::core::ffi::c_void;
        dst_index = (container as *mut ::core::ffi::c_char)
            .offset((*property_info).index_offset as isize)
            as *mut ::core::ffi::c_uint;
        match (*d).operation {
            D3D10_EOO_VAR | D3D10_EOO_CONST_INDEX => {
                v = (*d).__bindgen_anon_1.var.v;
                count = (if (*(*v).type_).type_class as ::core::ffi::c_uint
                    == D3D10_SVC_VECTOR as ::core::ffi::c_uint
                {
                    4
                } else {
                    1
                }) as ::core::ffi::c_uint;
                j = 0 as ::core::ffi::c_uint;
                while j < count {
                    d3d10_effect_variable_get_raw_value(
                        v,
                        &raw mut value as *mut ::core::ffi::c_void,
                        ((*d).__bindgen_anon_1.var.offset as usize).wrapping_add(
                            (j as usize).wrapping_mul(core::mem::size_of::<uint32_t>() as usize),
                        ) as ::core::ffi::c_uint,
                        core::mem::size_of::<uint32_t>() as ::core::ffi::c_uint,
                    );
                    d3d10_effect_read_numeric_value(
                        value,
                        (*(*v).type_).basetype as D3D_SHADER_VARIABLE_TYPE,
                        (*property_info).type_,
                        dst,
                        j,
                    );
                    j = j.wrapping_add(1);
                }
            }
            D3D10_EOO_INDEX_EXPRESSION => {
                v = (*d).__bindgen_anon_1.index_expr.v;
                hr = d3d10_effect_preshader_eval(&raw mut (*d).__bindgen_anon_1.index_expr.index);
                if hr < 0 as HRESULT {
                    WARN!(
                        b"Failed to evaluate index expression, hr %#lx.\n\0".as_ptr() as PCHAR,
                        hr,
                    );
                    return;
                }
                variable_idx = *(*d).__bindgen_anon_1.index_expr.index.reg_tables
                    [D3D10_REG_TABLE_RESULT as usize]
                    .__bindgen_anon_1
                    .dword as ::core::ffi::c_uint;
                if variable_idx >= (*(*v).type_).element_count {
                    WARN!(
                        b"Expression evaluated to invalid index value %u, array %s of size %u.\n\0"
                            .as_ptr() as PCHAR,
                        variable_idx,
                        debugstr_a((*v).name),
                        (*(*v).type_).element_count,
                    );
                    variable_idx = 0 as ::core::ffi::c_uint;
                }
                match (*property_info).type_ as ::core::ffi::c_uint {
                    D3D10_SVT_VERTEXSHADER | D3D10_SVT_PIXELSHADER | D3D10_SVT_GEOMETRYSHADER => {
                        let ref mut fresh22 = *(dst as *mut *mut ::core::ffi::c_void);
                        *fresh22 = v as *mut ::core::ffi::c_void;
                        *dst_index = variable_idx;
                    }
                    _ => {
                        let ref mut fresh23 = *(dst as *mut *mut ::core::ffi::c_void);
                        *fresh23 = (*v).elements.offset(variable_idx as isize)
                            as *mut d3d10_effect_variable
                            as *mut ::core::ffi::c_void;
                    }
                }
            }
            D3D10_EOO_VALUE_EXPRESSION => {
                if (*property_info).type_ as ::core::ffi::c_uint
                    != D3D10_SVT_UINT as ::core::ffi::c_uint
                    && (*property_info).type_ as ::core::ffi::c_uint
                        != D3D10_SVT_FLOAT as ::core::ffi::c_uint
                    && (*property_info).type_ as ::core::ffi::c_uint
                        != D3D10_SVT_BOOL as ::core::ffi::c_uint
                {
                    return;
                }
                hr = d3d10_effect_preshader_eval(&raw mut (*d).__bindgen_anon_1.value_expr.value);
                if hr < 0 as HRESULT {
                    WARN!(
                        b"Failed to evaluate value expression, hr %#lx.\n\0".as_ptr() as PCHAR,
                        hr,
                    );
                    return;
                }
                table = (&raw mut (*d).__bindgen_anon_1.value_expr.value.reg_tables
                    as *mut d3d10_reg_table)
                    .offset(D3D10_REG_TABLE_RESULT as isize)
                    as *mut d3d10_reg_table;
                if (*property_info).size != (*table).count {
                    WARN!(
                        b"Unexpected value expression output size %u, property size %u.\n\0"
                            .as_ptr() as PCHAR,
                        (*table).count,
                        (*property_info).size,
                    );
                    return;
                }
                memcpy(
                    dst,
                    (*table).__bindgen_anon_1.f as *const ::core::ffi::c_void,
                    (((*property_info).size as SIZE_T)
                        .wrapping_mul(core::mem::size_of::<f32>() as SIZE_T)) as _,
                );
            }
            _ => {
                FIXME!(
                    b"Unsupported property update for %u.\n\0".as_ptr() as PCHAR,
                    (*d).operation,
                );
            }
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn d3d_array_reserve(elements: *mut *mut core::ffi::c_void, capacity: *mut SIZE_T, count: SIZE_T, size: SIZE_T) -> BOOL {
    let mut max_capacity: SIZE_T;
    let mut new_capacity: SIZE_T;
    let mut new_elements: *mut core::ffi::c_void;

    if count <= *capacity {
        return (TRUE) as BOOL;
    }

    max_capacity = (!(0 as SIZE_T)) / size;
    if count > max_capacity {
        return (FALSE) as BOOL;
    }

    new_capacity = max!(1, *capacity);
    while new_capacity < count && new_capacity <= max_capacity / 2 {
        new_capacity = new_capacity.wrapping_mul(2);
    }
    if new_capacity < count {
        new_capacity = count;
    }

    new_elements = realloc(*elements, (new_capacity.wrapping_mul(size)) as _);
    if new_elements.is_null() {
        return (FALSE) as BOOL;
    }

    *elements = new_elements;
    *capacity = new_capacity;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn require_space(offset: size_t, count: size_t, size: size_t, data_size: size_t) -> BOOL {
    (count == 0 || data_size.wrapping_sub(offset) / count >= size) as BOOL
}
unsafe extern "C" fn fx10_get_string(data: *const c_char, data_size: size_t, offset: uint32_t, s: *mut *const c_char, l: *mut size_t) -> BOOL {
    let mut len: size_t;
    let mut max_len: size_t;

    if offset as size_t >= data_size {
        WARN!(b"Invalid offset %#x (data size %#Ix).\n\0".as_ptr() as PCHAR, offset, data_size);
        return (FALSE) as BOOL;
    }

    max_len = data_size - offset as size_t;
    len = strnlen(data.add(offset as usize), max_len);
    if len == 0 {
        *s = core::ptr::null();
        *l = 0;
        return (TRUE) as BOOL;
    }

    if len == max_len {
        return (FALSE) as BOOL;
    }

    *s = data.add(offset as usize);
    len += 1;
    *l = len;

    return (TRUE) as BOOL;
}
unsafe extern "C" fn fx10_copy_string(data: *const c_char, data_size: size_t, offset: DWORD, s: *mut *mut c_char) -> BOOL {
    let mut p: *const c_char = core::ptr::null();
    let mut len: size_t = 0;
    if fx10_get_string(data, data_size, offset as uint32_t, &mut p, &mut len) == 0 {
        return (FALSE) as BOOL;
    }
    if p.is_null() {
        *s = core::ptr::null_mut();
        return (TRUE) as BOOL;
    }
    *s = malloc(len) as *mut c_char;
    if (*s).is_null() {
        ERR!(b"Failed to allocate string memory.\n\0".as_ptr() as PCHAR);
        return (FALSE) as BOOL;
    }
    memcpy(*s as *mut c_void, p as *const c_void, len);
    (TRUE as i32)
}
unsafe extern "C" fn copy_name(ptr: *const core::ffi::c_char, name: *mut PCHAR) -> BOOL {
    if ptr.is_null() || *ptr == 0 {
        return (TRUE) as BOOL;
    }
    *name = strdup(ptr);
    if (*name).is_null() {
        ERR!(b"Failed to allocate name memory.\n\0".as_ptr() as PCHAR);
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}
unsafe extern "C" fn d3d10_effect_get_buffer_by_name(
    effect: *mut d3d10_effect,
    name: *const ::core::ffi::c_char,
) -> *mut d3d10_effect_variable {
    let mut i: ::core::ffi::c_uint = 0;
    while i < (*effect).local_buffer_count {
        let l: *mut d3d10_effect_variable = (*effect).local_buffers.offset(i as isize);
        if !(*l).name.is_null() && strcmp((*l).name, name) == 0 {
            return l;
        }
        i = i.wrapping_add(1);
    }
    if !(*effect).pool.is_null() {
        d3d10_effect_get_buffer_by_name((*effect).pool, name)
    } else {
        core::ptr::null_mut()
    }
}
unsafe extern "C" fn d3d10_effect_get_variable_by_name(
    effect: *const d3d10_effect,
    name: *const core::ffi::c_char,
) -> *mut d3d10_effect_variable {
    let mut v: *mut d3d10_effect_variable = core::ptr::null_mut();
    let mut i: core::ffi::c_uint = 0;
    let mut j: core::ffi::c_uint;

    while i < (*effect).local_buffer_count {
        j = 0;
        while j < (*(*(*effect).local_buffers.add(i as usize)).type_).member_count {
            v = (*(*effect).local_buffers.add(i as usize)).members.add(j as usize);
            if !(*v).name.is_null() && strcmp((*v).name, name) == 0 {
                return v;
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    i = 0;
    while i < (*effect).object_count {
        let v_0: *mut d3d10_effect_variable = (*effect).object_variables.add(i as usize);
        if !(*v_0).name.is_null() && strcmp((*v_0).name, name) == 0 {
            return v_0;
        }
        i = i.wrapping_add(1);
    }

    if !(*effect).pool.is_null() {
        d3d10_effect_get_variable_by_name((*effect).pool, name)
    } else {
        core::ptr::null_mut()
    }
}
unsafe extern "C" fn get_fx10_shader_resources(v: *mut d3d10_effect_variable) -> HRESULT {
    let sv: *mut d3d10_effect_shader_variable = &raw mut (*v).u.shader;
    let mut sr: *mut d3d10_effect_shader_resource = core::ptr::null_mut();
    let mut bind_desc: D3D10_SHADER_INPUT_BIND_DESC = core::mem::zeroed();
    let mut desc: D3D10_SHADER_DESC = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint;

    (((*(*(*sv).reflection).lpVtbl).GetDesc).unwrap_unchecked())((*sv).reflection, &raw mut desc);
    (*sv).resource_count = desc.BoundResources as ::core::ffi::c_uint;

    (*sv).resources = calloc(
        ((*sv).resource_count as size_t) as _,
        (::core::mem::size_of::<d3d10_effect_shader_resource>() as size_t) as _,
    ) as *mut d3d10_effect_shader_resource;
    if (*sv).resources.is_null() {
        ERR!(
            b"Failed to allocate shader resource binding information memory.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return E_OUTOFMEMORY;
    }

    i = 0 as ::core::ffi::c_uint;
    while i < desc.BoundResources {
        (((*(*(*sv).reflection).lpVtbl).GetResourceBindingDesc).unwrap_unchecked())(
            (*sv).reflection,
            i as UINT,
            &raw mut bind_desc,
        );
        sr = (*sv).resources.offset(i as isize);

        (*sr).in_type = bind_desc.Type;
        (*sr).bind_point = bind_desc.BindPoint as ::core::ffi::c_uint;
        (*sr).bind_count = bind_desc.BindCount as ::core::ffi::c_uint;

        let t = bind_desc.Type as ::core::ffi::c_uint;
        if t == D3D10_SIT_CBUFFER || t == D3D10_SIT_TBUFFER {
            if (*sr).bind_count != 1 {
                WARN!(
                    b"Unexpected bind count %u for a buffer %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    bind_desc.BindCount,
                    debugstr_a(bind_desc.Name),
                );
                return E_UNEXPECTED;
            }
            (*sr).variable = d3d10_effect_get_buffer_by_name((*v).effect, bind_desc.Name);
        } else if t == D3D10_SIT_SAMPLER || t == D3D10_SIT_TEXTURE {
            (*sr).variable = d3d10_effect_get_variable_by_name((*v).effect, bind_desc.Name);
        }

        if (*sr).variable.is_null() {
            WARN!(
                b"Failed to find shader resource.\n\0".as_ptr() as *const ::core::ffi::c_char,
            );
            return E_FAIL;
        }

        i = i.wrapping_add(1);
    }

    S_OK
}
unsafe extern "C" fn d3d10_effect_cleanup_so_decl(so_decl: *mut d3d10_effect_so_decl) {
    free((*so_decl).entries as *mut core::ffi::c_void);
    free((*so_decl).decl as *mut core::ffi::c_void);
    memset(so_decl as *mut core::ffi::c_void, 0, core::mem::size_of::<d3d10_effect_so_decl>());
}
unsafe extern "C" fn d3d10_effect_parse_stream_output_declaration(decl: *const c_char, so_decl: *mut d3d10_effect_so_decl) -> HRESULT {
    let xyzw: *const c_char = b"xyzw\0".as_ptr() as *const c_char;
    let rgba: *const c_char = b"rgba\0".as_ptr() as *const c_char;
    let mut p: *mut c_char = core::ptr::null_mut();
    let mut ptr: *mut c_char = core::ptr::null_mut();
    let mut end: *mut c_char = core::ptr::null_mut();
    let mut next: *mut c_char = core::ptr::null_mut();
    let mut mask: *mut c_char = core::ptr::null_mut();
    let mut m: *mut c_char = core::ptr::null_mut();
    let mut slot: *mut c_char = core::ptr::null_mut();
    let mut e: D3D10_SO_DECLARATION_ENTRY = core::mem::zeroed();
    let mut len: c_uint = 0;
    let mut failed = false;

    memset(
        so_decl as *mut c_void,
        0 as c_int,
        core::mem::size_of::<d3d10_effect_so_decl>() as size_t,
    );

    (*so_decl).decl = strdup(decl);
    if (*so_decl).decl.is_null() {
        return E_OUTOFMEMORY;
    }

    p = (*so_decl).decl;

    's_24: loop {
        if !(!p.is_null() && *p != 0) {
            break 's_24;
        }

        memset(
            &mut e as *mut D3D10_SO_DECLARATION_ENTRY as *mut c_void,
            0 as c_int,
            core::mem::size_of::<D3D10_SO_DECLARATION_ENTRY>() as size_t,
        );

        end = strchr(p, ';' as c_int);
        next = if !end.is_null() {
            end.offset(1 as isize)
        } else {
            p.offset(strlen(p) as isize)
        };

        len = next.offset_from(p) as c_longlong as c_uint;
        if !end.is_null() {
            len = len.wrapping_sub(1);
        }

        while len != 0 && isspace(*p as c_int) != 0 {
            len = len.wrapping_sub(1);
            p = p.offset(1);
        }
        while len != 0
            && isspace(
                *p.offset(len.wrapping_sub(1 as c_uint) as isize) as c_int,
            ) != 0
        {
            len = len.wrapping_sub(1);
        }

        *p.offset(len as isize) = 0 as c_char;

        slot = strchr(p, ':' as c_int);
        if !slot.is_null() {
            *slot = 0 as c_char;

            ptr = p;
            while *ptr != 0 {
                if isdigit(*ptr as c_int) == 0 {
                    WARN!(
                        b"Invalid output slot %s.\n\0".as_ptr() as PCHAR,
                        debugstr_a(p),
                    );
                    failed = true;
                    break 's_24;
                }
                ptr = ptr.offset(1);
            }

            e.OutputSlot = atoi(p) as BYTE;
            p = slot.offset(1 as isize);
        }

        mask = strchr(p, '.' as c_int);
        if !mask.is_null() {
            *mask = 0 as c_char;
            mask = mask.offset(1);

            m = strstr(xyzw, mask);
            if !m.is_null() {
                e.StartComponent = m.offset_from(xyzw) as c_longlong as BYTE;
            } else {
                m = strstr(rgba, mask);
                if !m.is_null() {
                    e.StartComponent = m.offset_from(rgba) as c_longlong as BYTE;
                } else {
                    WARN!(
                        b"Invalid component mask %s.\n\0".as_ptr() as PCHAR,
                        debugstr_a(mask),
                    );
                    failed = true;
                    break 's_24;
                }
            }

            e.ComponentCount = strlen(mask) as BYTE;
        } else {
            e.StartComponent = 0 as BYTE;
            e.ComponentCount = 4 as BYTE;
        }

        len = strlen(p) as c_uint;
        while isdigit(
            *p.offset(len.wrapping_sub(1 as c_uint) as isize) as c_int,
        ) != 0
        {
            len = len.wrapping_sub(1);
        }

        if *p.offset(len as isize) != 0 {
            e.SemanticIndex = atoi(p.offset(len as isize)) as UINT;
            *p.offset(len as isize) = 0 as c_char;
        }

        e.SemanticName = if stricmp(p, b"$SKIP\0".as_ptr() as *const c_char) != 0 {
            p
        } else {
            core::ptr::null_mut()
        };

        if d3d_array_reserve(
            core::ptr::addr_of_mut!((*so_decl).entries) as *mut *mut c_void,
            core::ptr::addr_of_mut!((*so_decl).capacity),
            (*so_decl).count.wrapping_add(1 as SIZE_T),
            core::mem::size_of::<D3D10_SO_DECLARATION_ENTRY>() as SIZE_T,
        ) == 0
        {
            failed = true;
            break 's_24;
        }

        let fresh = (*so_decl).count;
        (*so_decl).count = (*so_decl).count.wrapping_add(1);
        *(*so_decl).entries.offset(fresh as isize) = e;

        if e.OutputSlot as c_int == 0 as c_int {
            (*so_decl).stride = ((*so_decl).stride as c_ulonglong).wrapping_add(
                (e.ComponentCount as usize).wrapping_mul(core::mem::size_of::<c_float>() as usize)
                    as c_ulonglong,
            ) as c_uint;
        }

        p = next;
    }

    if failed {
        d3d10_effect_cleanup_so_decl(so_decl);
        return E_FAIL;
    }

    S_OK
}
unsafe extern "C" fn parse_fx10_shader(data: *const c_char, data_size: size_t, offset: uint32_t, v: *mut d3d10_effect_variable) -> HRESULT {
    let device: *mut ID3D10Device = (*(*v).effect).device;
    let mut dxbc_size: uint32_t;
    let mut ptr: *const c_char;
    let mut hr: HRESULT;

    if (*(*v).effect).shaders.current >= (*(*v).effect).shaders.count {
        WARN!("Invalid effect? Used shader current(%u) >= used shader count(%u)\n",
                (*(*v).effect).shaders.current, (*(*v).effect).shaders.count);
        return E_FAIL;
    }

    let fresh19 = (*(*v).effect).shaders.current;
    (*(*v).effect).shaders.current = (*(*v).effect).shaders.current.wrapping_add(1);
    *(*(*v).effect).shaders.v.offset(fresh19 as isize) = v;

    if offset as size_t >= data_size
        || require_space(offset as size_t, 1, core::mem::size_of::<uint32_t>() as size_t, data_size) == 0
    {
        WARN!("Invalid offset %#x (data size %#Ix).\n", offset, data_size);
        return E_FAIL;
    }

    ptr = data.offset(offset as isize);
    dxbc_size = read_u32(core::ptr::addr_of_mut!(ptr));

    if require_space(ptr.offset_from(data) as core::ffi::c_longlong as size_t, 1, dxbc_size as size_t, data_size) == 0
    {
        WARN!("Invalid dxbc size %#x (data size %#Ix, offset %#x).\n", offset, data_size, offset);
        return E_FAIL;
    }

    if dxbc_size == 0 {
        return S_OK;
    }

    hr = D3D10ReflectShader(ptr as *const c_void, dxbc_size as SIZE_T, core::ptr::addr_of_mut!((*v).u.shader.reflection));
    if hr < 0 {
        return hr;
    }

    D3DGetInputSignatureBlob(ptr as *const c_void, dxbc_size as SIZE_T, core::ptr::addr_of_mut!((*v).u.shader.input_signature));

    hr = D3DCreateBlob(dxbc_size as SIZE_T, core::ptr::addr_of_mut!((*v).u.shader.bytecode));
    if hr < 0 {
        return hr;
    }

    memcpy(ID3D10Blob_GetBufferPointer((*v).u.shader.bytecode), ptr as *const c_void, dxbc_size as size_t);

    hr = get_fx10_shader_resources(v);
    if hr < 0 {
        return hr;
    }

    match (*(*v).type_).basetype as c_uint {
        D3D10_SVT_VERTEXSHADER => {
            hr = ID3D10Device_CreateVertexShader(device, ptr as *const c_void, dxbc_size as SIZE_T, core::ptr::addr_of_mut!((*v).u.shader.shader.vs));
        }
        D3D10_SVT_PIXELSHADER => {
            hr = ID3D10Device_CreatePixelShader(device, ptr as *const c_void, dxbc_size as SIZE_T, core::ptr::addr_of_mut!((*v).u.shader.shader.ps));
        }
        D3D10_SVT_GEOMETRYSHADER => {
            if !(*v).u.shader.stream_output_declaration.is_null() {
                let mut so_decl: d3d10_effect_so_decl = core::mem::zeroed();

                hr = d3d10_effect_parse_stream_output_declaration((*v).u.shader.stream_output_declaration, core::ptr::addr_of_mut!(so_decl));
                if hr < 0 {
                    WARN!("Failed to parse stream output declaration, hr %#lx.\n", hr);
                } else {
                    hr = ID3D10Device_CreateGeometryShaderWithStreamOutput(device, ptr as *const c_void, dxbc_size as SIZE_T,
                            so_decl.entries, so_decl.count as UINT, so_decl.stride as UINT, core::ptr::addr_of_mut!((*v).u.shader.shader.gs));

                    d3d10_effect_cleanup_so_decl(core::ptr::addr_of_mut!(so_decl));
                }
            } else {
                hr = ID3D10Device_CreateGeometryShader(device, ptr as *const c_void, dxbc_size as SIZE_T, core::ptr::addr_of_mut!((*v).u.shader.shader.gs));
            }
        }
        _ => {
            ERR!("This should not happen!\n");
            return E_FAIL;
        }
    }

    return hr;
}
unsafe extern "C" fn d3d10_variable_class(c: uint32_t, is_column_major: BOOL) -> D3D10_SHADER_VARIABLE_CLASS {
    match c {
        1 => return D3D10_SVC_SCALAR,
        2 => return D3D10_SVC_VECTOR,
        3 => {
            if is_column_major != 0 {
                return D3D10_SVC_MATRIX_COLUMNS;
            } else {
                return D3D10_SVC_MATRIX_ROWS;
            }
        }
        _ => {
            WINE_FIXME!("Unknown variable class %#x.\n", c);
            return 0;
        }
    }
}
unsafe extern "C" fn d3d10_variable_type(t: uint32_t, is_object: BOOL, flags: *mut uint32_t) -> D3D10_SHADER_VARIABLE_TYPE {
    *flags = 0;

    if is_object != 0 {
        match t {
            1 => return D3D10_SVT_STRING,
            2 => return D3D10_SVT_BLEND,
            3 => return D3D10_SVT_DEPTHSTENCIL,
            4 => return D3D10_SVT_RASTERIZER,
            5 => return D3D10_SVT_PIXELSHADER,
            6 => return D3D10_SVT_VERTEXSHADER,
            7 => return D3D10_SVT_GEOMETRYSHADER,
            8 => {
                *flags = D3D10_EOT_FLAG_GS_SO;
                return D3D10_SVT_GEOMETRYSHADER;
            }
            9 => return D3D10_SVT_TEXTURE,
            10 => return D3D10_SVT_TEXTURE1D,
            11 => return D3D10_SVT_TEXTURE1DARRAY,
            12 => return D3D10_SVT_TEXTURE2D,
            13 => return D3D10_SVT_TEXTURE2DARRAY,
            14 => return D3D10_SVT_TEXTURE2DMS,
            15 => return D3D10_SVT_TEXTURE2DMSARRAY,
            16 => return D3D10_SVT_TEXTURE3D,
            17 => return D3D10_SVT_TEXTURECUBE,
            19 => return D3D10_SVT_RENDERTARGETVIEW,
            20 => return D3D10_SVT_DEPTHSTENCILVIEW,
            21 => return D3D10_SVT_SAMPLER,
            22 => return D3D10_SVT_BUFFER,
            _ => {
                WINE_FIXME!("Unknown variable type %#x.\n", t);
                return D3D10_SVT_VOID;
            }
        }
    } else {
        match t {
            1 => return D3D10_SVT_FLOAT,
            2 => return D3D10_SVT_INT,
            3 => return D3D10_SVT_UINT,
            4 => return D3D10_SVT_BOOL,
            _ => {
                WINE_FIXME!("Unknown variable type %#x.\n", t);
                return D3D10_SVT_VOID;
            }
        }
    }
}
unsafe extern "C" fn parse_fx10_type(data: *const c_char, data_size: size_t, mut offset: uint32_t, t: *mut d3d10_effect_type) -> HRESULT {
    // effect.c's function-local `union { struct numeric_type type; uint32_t data; } numeric;`
    #[repr(C)]
    #[derive(Copy, Clone)]
    union C2RustUnnamed_32 {
        type_: numeric_type,
        data: uint32_t,
    }
    let mut typeinfo: uint32_t = 0;
    let mut type_flags: uint32_t = 0;
    let mut type_kind: uint32_t = 0;
    let mut numeric: C2RustUnnamed_32 = core::mem::zeroed();
    let mut ptr: *const c_char = core::ptr::null();
    let mut i: c_uint = 0;

    if offset as size_t >= data_size
        || require_space(offset as size_t, 6, core::mem::size_of::<DWORD>() as size_t, data_size) == 0
    {
        WARN!("Invalid offset %#x (data size %#Ix).\n", offset, data_size);
        return E_FAIL;
    }

    ptr = data.offset(offset as isize);
    offset = read_u32(&mut ptr);

    TRACE!("Type name at offset %#x.\n", offset);

    if fx10_copy_string(data, data_size, offset as DWORD, &mut (*t).name) == 0 {
        ERR!("Failed to copy name.\n");
        return E_OUTOFMEMORY;
    }

    TRACE!("Type name: %s.\n", debugstr_a((*t).name));

    type_kind = read_u32(&mut ptr);

    TRACE!("Kind: %u.\n", type_kind);

    (*t).element_count = read_u32(&mut ptr) as c_uint;

    TRACE!("Element count: %u.\n", (*t).element_count);

    (*t).size_unpacked = read_u32(&mut ptr) as c_uint;

    TRACE!("Unpacked size: %#x.\n", (*t).size_unpacked);

    (*t).stride = read_u32(&mut ptr) as c_uint;

    TRACE!("Stride: %#x.\n", (*t).stride);

    (*t).size_packed = read_u32(&mut ptr) as c_uint;

    TRACE!("Packed size %#x.\n", (*t).size_packed);

    match type_kind {
        1 => {
            TRACE!("Type is numeric.\n");

            if require_space(ptr.offset_from(data) as size_t, 1, core::mem::size_of::<C2RustUnnamed_32>() as size_t, data_size) == 0
            {
                WARN!("Invalid offset %#x (data size %#Ix).\n", offset, data_size);
                return E_FAIL;
            }

            numeric.data = read_u32(&mut ptr);
            (*t).member_count = 0;
            (*t).column_count = numeric.type_.columns() as c_uint;
            (*t).row_count = numeric.type_.rows() as c_uint;
            (*t).basetype = d3d10_variable_type(numeric.type_.base_type(), (FALSE) as BOOL, &mut type_flags);
            (*t).type_class = d3d10_variable_class(numeric.type_.type_class(), numeric.type_.column_major() as BOOL);

            TRACE!("Type description: %#x.\n", numeric.data);
            TRACE!("\tcolumns: %u.\n", (*t).column_count);
            TRACE!("\trows: %u.\n", (*t).row_count);
            TRACE!("\tbasetype: %s.\n", debug_d3d10_shader_variable_type((*t).basetype));
            TRACE!("\tclass: %s.\n", debug_d3d10_shader_variable_class((*t).type_class));
            TRACE!("\tunknown bits: %#x.\n", numeric.type_.unknown() as c_int);
        }
        2 => {
            TRACE!("Type is an object.\n");

            if require_space(ptr.offset_from(data) as size_t, 1, core::mem::size_of::<uint32_t>() as size_t, data_size) == 0
            {
                WARN!("Invalid offset %#x (data size %#Ix).\n", offset, data_size);
                return E_FAIL;
            }

            typeinfo = read_u32(&mut ptr);
            (*t).member_count = 0;
            (*t).column_count = 0;
            (*t).row_count = 0;
            (*t).basetype = d3d10_variable_type(typeinfo, (TRUE) as BOOL, &mut type_flags);
            (*t).type_class = D3D10_SVC_OBJECT;
            (*t).flags = type_flags;

            TRACE!("Type description: %#x.\n", typeinfo);
            TRACE!("\tbasetype: %s.\n", debug_d3d10_shader_variable_type((*t).basetype));
            TRACE!("\tclass: %s.\n", debug_d3d10_shader_variable_class((*t).type_class));
            TRACE!("\tflags: %#x.\n", (*t).flags);
        }
        3 => {
            TRACE!("Type is a structure.\n");

            if require_space(ptr.offset_from(data) as size_t, 1, core::mem::size_of::<c_uint>() as size_t, data_size) == 0
            {
                WARN!("Invalid offset %#x (data size %#Ix).\n", offset, data_size);
                return E_FAIL;
            }

            (*t).member_count = read_u32(&mut ptr) as c_uint;

            TRACE!("Member count: %u.\n", (*t).member_count);

            (*t).column_count = 0;
            (*t).row_count = 0;
            (*t).basetype = 0;
            (*t).type_class = D3D10_SVC_STRUCT;

            (*t).members = calloc(((*t).member_count as size_t) as _, (core::mem::size_of::<d3d10_effect_type_member>() as size_t) as _) as *mut d3d10_effect_type_member;
            if (*t).members.is_null() {
                ERR!("Failed to allocate members memory.\n");
                return E_OUTOFMEMORY;
            }

            if require_space(ptr.offset_from(data) as size_t, (*t).member_count as size_t, (4 as size_t).wrapping_mul(core::mem::size_of::<DWORD>() as size_t), data_size) == 0
            {
                WARN!("Invalid member count %#x (data size %#Ix, offset %#x).\n", (*t).member_count, data_size, offset);
                return E_FAIL;
            }

            i = 0;
            while i < (*t).member_count {
                let typem: *mut d3d10_effect_type_member = (*t).members.offset(i as isize);

                offset = read_u32(&mut ptr);

                TRACE!("Member name at offset %#x.\n", offset);

                if fx10_copy_string(data, data_size, offset as DWORD, &mut (*typem).name) == 0 {
                    ERR!("Failed to copy name.\n");
                    return E_OUTOFMEMORY;
                }

                TRACE!("Member name: %s.\n", debugstr_a((*typem).name));

                offset = read_u32(&mut ptr);

                TRACE!("Member semantic at offset %#x.\n", offset);

                if fx10_copy_string(data, data_size, offset as DWORD, &mut (*typem).semantic) == 0 {
                    ERR!("Failed to copy semantic.\n");
                    return E_OUTOFMEMORY;
                }

                TRACE!("Member semantic: %s.\n", debugstr_a((*typem).semantic));

                (*typem).buffer_offset = read_u32(&mut ptr);

                TRACE!("Member offset in struct: %#x.\n", (*typem).buffer_offset);

                offset = read_u32(&mut ptr);

                TRACE!("Member type info at offset %#x.\n", offset);

                (*typem).type_ = get_fx10_type((*t).effect as *mut d3d10_effect, data, data_size, offset);
                if (*typem).type_.is_null() {
                    ERR!("Failed to get variable type.\n");
                    return E_FAIL;
                }

                i = i.wrapping_add(1);
            }
        }
        _ => {
            FIXME!("Unhandled type kind %#x.\n", type_kind);
            return E_FAIL;
        }
    }

    if (*t).element_count != 0 {
        TRACE!("Elementtype for type at offset: %#lx\n", (*t).id);

        (*t).elementtype = calloc(1, (core::mem::size_of::<d3d10_effect_type>() as size_t) as _) as *mut d3d10_effect_type;
        if (*t).elementtype.is_null() {
            ERR!("Failed to allocate members memory.\n");
            return E_OUTOFMEMORY;
        }

        (*(*t).elementtype).ID3D10EffectType_iface.lpVtbl = &d3d10_effect_type_vtbl as *const _ as *const _;
        (*(*t).elementtype).effect = (*t).effect;

        if copy_name((*t).name, &mut (*(*t).elementtype).name) == 0 {
            ERR!("Failed to copy name.\n");
            return E_OUTOFMEMORY;
        }

        TRACE!("\tType name: %s.\n", debugstr_a((*(*t).elementtype).name));

        (*(*t).elementtype).element_count = 0;

        TRACE!("\tElement count: %u.\n", (*(*t).elementtype).element_count);

        (*(*t).elementtype).size_unpacked = (*t).size_packed.wrapping_div((*t).element_count);

        TRACE!("\tUnpacked size: %#x.\n", (*(*t).elementtype).size_unpacked);

        (*(*t).elementtype).stride = (*t).stride;

        TRACE!("\tStride: %#x.\n", (*(*t).elementtype).stride);

        (*(*t).elementtype).size_packed = (*t).size_packed.wrapping_div((*t).element_count);

        TRACE!("\tPacked size: %#x.\n", (*(*t).elementtype).size_packed);

        (*(*t).elementtype).member_count = (*t).member_count;

        TRACE!("\tMember count: %u.\n", (*(*t).elementtype).member_count);

        (*(*t).elementtype).column_count = (*t).column_count;

        TRACE!("\tColumns: %u.\n", (*(*t).elementtype).column_count);

        (*(*t).elementtype).row_count = (*t).row_count;

        TRACE!("\tRows: %u.\n", (*(*t).elementtype).row_count);

        (*(*t).elementtype).basetype = (*t).basetype;

        TRACE!("\tBasetype: %s.\n", debug_d3d10_shader_variable_type((*(*t).elementtype).basetype));

        (*(*t).elementtype).type_class = (*t).type_class;

        TRACE!("\tClass: %s.\n", debug_d3d10_shader_variable_class((*(*t).elementtype).type_class));

        (*(*t).elementtype).members = (*t).members;
    }

    return S_OK;
}
unsafe extern "C" fn get_fx10_type(effect: *mut d3d10_effect, data: *const c_char, data_size: size_t, mut offset: uint32_t) -> *mut d3d10_effect_type {
    let mut type_0: *mut d3d10_effect_type;
    let mut entry: *mut wine_rb_entry;
    let mut hr: HRESULT;

    entry = wine_rb_get(&raw mut (*effect).types, &raw mut offset as *const c_void);
    if !entry.is_null() {
        // WINE_RB_ENTRY_VALUE, as the C writes it. The translation had baked in 32, the
        // offset of `entry` only on 64-bit; on i386 that returned a misaligned pointer.
        return WINE_RB_ENTRY_VALUE!(entry, d3d10_effect_type, entry);
    }

    type_0 = calloc((1 as size_t) as _, (::core::mem::size_of::<d3d10_effect_type>() as size_t) as _) as *mut d3d10_effect_type;
    if type_0.is_null() {
        ERR!("Failed to allocate type memory.\n");
        return core::ptr::null_mut();
    }

    (*type_0).ID3D10EffectType_iface.lpVtbl = &raw const d3d10_effect_type_vtbl as *const ID3D10EffectTypeVtbl;
    (*type_0).id = offset as DWORD;
    (*type_0).effect = effect;
    hr = parse_fx10_type(data, data_size, offset, type_0);
    if hr < 0 {
        ERR!("Failed to parse type info, hr %#lx.\n", hr);
        free(type_0 as *mut c_void);
        return core::ptr::null_mut();
    }

    if wine_rb_put(&raw mut (*effect).types, &raw mut offset as *const c_void, &raw mut (*type_0).entry) == -1 {
        ERR!("Failed to insert type entry.\n");
        free(type_0 as *mut c_void);
        return core::ptr::null_mut();
    }

    type_0
}
unsafe extern "C" fn set_variable_vtbl(v: *mut d3d10_effect_variable) {
    let vtbl: *mut *const ID3D10EffectVariableVtbl = &raw mut (*v).ID3D10EffectVariable_iface.lpVtbl;
    match (*(*v).type_).type_class as ::core::ffi::c_uint {
        D3D10_SVC_SCALAR => {
            *vtbl = &raw const d3d10_effect_scalar_variable_vtbl as *const ID3D10EffectVariableVtbl;
        }
        D3D10_SVC_VECTOR => {
            *vtbl = &raw const d3d10_effect_vector_variable_vtbl as *const ID3D10EffectVariableVtbl;
        }
        D3D10_SVC_MATRIX_ROWS | D3D10_SVC_MATRIX_COLUMNS => {
            *vtbl = &raw const d3d10_effect_matrix_variable_vtbl as *const ID3D10EffectVariableVtbl;
        }
        D3D10_SVC_STRUCT => {
            *vtbl = &raw const d3d10_effect_variable_vtbl as *const ID3D10EffectVariableVtbl;
        }
        D3D10_SVC_OBJECT => match (*(*v).type_).basetype as ::core::ffi::c_uint {
            D3D10_SVT_STRING => {
                *vtbl = &raw const d3d10_effect_string_variable_vtbl as *const ID3D10EffectVariableVtbl;
            }
            D3D10_SVT_TEXTURE
            | D3D10_SVT_TEXTURE1D
            | D3D10_SVT_TEXTURE1DARRAY
            | D3D10_SVT_TEXTURE2D
            | D3D10_SVT_TEXTURE2DARRAY
            | D3D10_SVT_TEXTURE2DMS
            | D3D10_SVT_TEXTURE2DMSARRAY
            | D3D10_SVT_TEXTURE3D
            | D3D10_SVT_TEXTURECUBE
            | D3D10_SVT_BUFFER => {
                *vtbl = &raw const d3d10_effect_shader_resource_variable_vtbl as *const ID3D10EffectVariableVtbl;
            }
            D3D10_SVT_RENDERTARGETVIEW => {
                *vtbl = &raw const d3d10_effect_render_target_view_variable_vtbl as *const ID3D10EffectVariableVtbl;
            }
            D3D10_SVT_DEPTHSTENCILVIEW => {
                *vtbl = &raw const d3d10_effect_depth_stencil_view_variable_vtbl as *const ID3D10EffectVariableVtbl;
            }
            D3D10_SVT_DEPTHSTENCIL => {
                *vtbl = &raw const d3d10_effect_depth_stencil_variable_vtbl as *const ID3D10EffectVariableVtbl;
            }
            D3D10_SVT_VERTEXSHADER | D3D10_SVT_GEOMETRYSHADER | D3D10_SVT_PIXELSHADER => {
                *vtbl = &raw const d3d10_effect_shader_variable_vtbl as *const ID3D10EffectVariableVtbl;
            }
            D3D10_SVT_BLEND => {
                *vtbl = &raw const d3d10_effect_blend_variable_vtbl as *const ID3D10EffectVariableVtbl;
            }
            D3D10_SVT_RASTERIZER => {
                *vtbl = &raw const d3d10_effect_rasterizer_variable_vtbl as *const ID3D10EffectVariableVtbl;
            }
            D3D10_SVT_SAMPLER => {
                *vtbl = &raw const d3d10_effect_sampler_variable_vtbl as *const ID3D10EffectVariableVtbl;
            }
            _ => {
                debug_d3d10_shader_variable_type((*(*v).type_).basetype);
                *vtbl = &raw const d3d10_effect_variable_vtbl as *const ID3D10EffectVariableVtbl;
            }
        },
        _ => {
            debug_d3d10_shader_variable_class((*(*v).type_).type_class);
            *vtbl = &raw const d3d10_effect_variable_vtbl as *const ID3D10EffectVariableVtbl;
        }
    }
}
unsafe extern "C" fn copy_variableinfo_from_type(v: *mut d3d10_effect_variable) -> HRESULT {
    let mut i: ::core::ffi::c_uint;
    let mut hr: HRESULT;

    if (*(*v).type_).member_count != 0 {
        (*v).members = calloc(
            ((*(*v).type_).member_count as usize) as _,
            (core::mem::size_of::<d3d10_effect_variable>()) as _,
        ) as *mut d3d10_effect_variable;
        if (*v).members.is_null() {
            return E_OUTOFMEMORY;
        }

        i = 0;
        while i < (*(*v).type_).member_count {
            let var: *mut d3d10_effect_variable = (*v).members.add(i as usize);
            let typem: *mut d3d10_effect_type_member = (*(*v).type_).members.add(i as usize);

            (*var).buffer = (*v).buffer;
            (*var).effect = (*v).effect;
            (*var).type_ = (*typem).type_;
            set_variable_vtbl(var);

            if copy_name((*typem).name, core::ptr::addr_of_mut!((*var).name)) == 0 {
                return E_OUTOFMEMORY;
            }

            if copy_name((*typem).semantic, core::ptr::addr_of_mut!((*var).semantic)) == 0 {
                return E_OUTOFMEMORY;
            }

            (*var).buffer_offset = (*v).buffer_offset.wrapping_add((*typem).buffer_offset);

            hr = copy_variableinfo_from_type(var);
            if hr < 0 {
                return hr;
            }
            i = i.wrapping_add(1);
        }
    }

    if (*(*v).type_).element_count != 0 {
        let mut bufferoffset: ::core::ffi::c_uint = (*v).buffer_offset as ::core::ffi::c_uint;

        (*v).elements = calloc(
            ((*(*v).type_).element_count as usize) as _,
            (core::mem::size_of::<d3d10_effect_variable>()) as _,
        ) as *mut d3d10_effect_variable;
        if (*v).elements.is_null() {
            return E_OUTOFMEMORY;
        }

        i = 0;
        while i < (*(*v).type_).element_count {
            let var_0: *mut d3d10_effect_variable = (*v).elements.add(i as usize);

            (*var_0).buffer = (*v).buffer;
            (*var_0).effect = (*v).effect;
            (*var_0).type_ = (*(*v).type_).elementtype;
            set_variable_vtbl(var_0);

            if copy_name((*v).name, core::ptr::addr_of_mut!((*var_0).name)) == 0 {
                return E_OUTOFMEMORY;
            }

            if copy_name((*v).semantic, core::ptr::addr_of_mut!((*var_0).semantic)) == 0 {
                return E_OUTOFMEMORY;
            }

            if i != 0 {
                bufferoffset = bufferoffset.wrapping_add((*(*v).type_).stride);
            }
            (*var_0).buffer_offset = bufferoffset as uint32_t;

            hr = copy_variableinfo_from_type(var_0);
            if hr < 0 {
                return hr;
            }
            i = i.wrapping_add(1);
        }
    }

    return S_OK;
}
unsafe extern "C" fn parse_fx10_variable_head(data: *const c_char, data_size: size_t, ptr: *mut *const c_char, v: *mut d3d10_effect_variable) -> HRESULT {
    let mut offset: uint32_t = read_u32(ptr);

    if fx10_copy_string(data, data_size, offset as DWORD, core::ptr::addr_of_mut!((*v).name)) == 0 {
        ERR!(b"Failed to copy name.\n\0".as_ptr() as *const c_char);
        return E_OUTOFMEMORY;
    }

    offset = read_u32(ptr);

    (*v).type_ = get_fx10_type((*v).effect, data, data_size, offset);
    if (*v).type_.is_null() {
        ERR!(b"Failed to get variable type.\n\0".as_ptr() as *const c_char);
        return E_FAIL;
    }
    set_variable_vtbl(v);

    (*v).explicit_bind_point = !0;

    if ((*(*v).effect).flags & D3D10_EFFECT_IS_POOL) != 0 {
        (*v).flag |= D3D10_EFFECT_VARIABLE_POOLED;
    }

    return copy_variableinfo_from_type(v);
}
unsafe extern "C" fn parse_fx10_annotation(data: *const c_char, data_size: size_t, ptr: *mut *const c_char, a: *mut d3d10_effect_variable) -> HRESULT {
    let mut offset: uint32_t = 0;
    let mut hr: HRESULT = 0;

    hr = parse_fx10_variable_head(data, data_size, ptr, a);
    if hr < 0 {
        return hr;
    }

    offset = read_u32(ptr);

    match (*(*a).type_).basetype {
        D3D10_SVT_STRING => {
            if fx10_copy_string(
                data,
                data_size,
                offset as DWORD,
                core::ptr::addr_of_mut!((*a).u.buffer.local_buffer) as *mut *mut c_char,
            ) == 0
            {
                ERR!(b"Failed to copy name.\n\0".as_ptr() as PCHAR);
                return E_OUTOFMEMORY;
            }
        }
        _ => {
            FIXME!(b"Unhandled object type %#x.\n\0".as_ptr() as PCHAR, (*(*a).type_).basetype);
        }
    }

    (*a).flag |= D3D10_EFFECT_VARIABLE_ANNOTATION as uint32_t;

    return S_OK;
}
unsafe extern "C" fn parse_fx10_annotations(data: *const core::ffi::c_char, data_size: usize, ptr: *mut *const core::ffi::c_char, effect: *mut d3d10_effect, annotations: *mut d3d10_effect_annotations) -> HRESULT {
    let mut i: core::ffi::c_uint;
    let mut hr: HRESULT;

    (*annotations).elements = calloc((*annotations).count as _, core::mem::size_of::<d3d10_effect_variable>() as _) as *mut d3d10_effect_variable;
    if (*annotations).elements.is_null() {
        ERR!(b"Failed to allocate annotations memory.\n\0".as_ptr() as PCHAR);
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < (*annotations).count {
        let a: *mut d3d10_effect_variable = (*annotations).elements.add(i as usize);

        (*a).effect = effect;
        (*a).buffer = core::ptr::addr_of_mut!(null_local_buffer);

        hr = parse_fx10_annotation(data, data_size, ptr, a);
        if hr < 0 {
            return hr;
        }
        i = i.wrapping_add(1);
    }

    S_OK
}
unsafe extern "C" fn parse_fx10_anonymous_shader(e: *mut d3d10_effect, basetype: D3D_SHADER_VARIABLE_TYPE, s: *mut d3d10_effect_anonymous_shader) -> HRESULT {
    let v: *mut d3d10_effect_variable = &raw mut (*s).shader;
    let t: *mut d3d10_effect_type = &raw mut (*s).type_;
    let mut name: *const core::ffi::c_char = core::ptr::null();
    match basetype {
        D3D10_SVT_VERTEXSHADER => {
            name = b"vertexshader\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D10_SVT_PIXELSHADER => {
            name = b"pixelshader\0".as_ptr() as *const core::ffi::c_char;
        }
        D3D10_SVT_GEOMETRYSHADER => {
            name = b"geometryshader\0".as_ptr() as *const core::ffi::c_char;
        }
        _ => {
            WARN!("Unhandled shader type %#x.\n", basetype);
            return E_FAIL;
        }
    }
    (*t).basetype = basetype as D3D10_SHADER_VARIABLE_TYPE;

    if copy_name(name, &raw mut (*t).name) == 0 {
        ERR!("Failed to copy name.\n");
        return E_OUTOFMEMORY;
    }

    TRACE!("Type name: %s.\n", debugstr_a((*t).name));

    (*t).type_class = D3D10_SVC_OBJECT;

    (*t).ID3D10EffectType_iface.lpVtbl = &raw const d3d10_effect_type_vtbl as *const ID3D10EffectTypeVtbl;

    (*v).type_ = t;
    (*v).effect = e;
    (*v).u.shader.set_isinline(1);
    set_variable_vtbl(v);

    if copy_name(
        b"$Anonymous\0".as_ptr() as *const core::ffi::c_char,
        &raw mut (*v).name,
    ) == 0
    {
        ERR!("Failed to copy semantic.\n");
        return E_OUTOFMEMORY;
    }

    TRACE!("Variable name: %s.\n", debugstr_a((*v).name));

    S_OK
}
unsafe extern "C" fn get_storage_info(id: D3D_SHADER_VARIABLE_TYPE) -> *const d3d10_effect_state_storage_info {
    let mut i: u32 = 0;

    while (i as usize) < (ARRAY_SIZE!(d3d10_effect_state_storage_info) as usize) {
        if d3d10_effect_state_storage_info[i as usize].id == id {
            return core::ptr::addr_of!(d3d10_effect_state_storage_info[i as usize]);
        }
        i = i.wrapping_add(1);
    }

    core::ptr::null()
}
unsafe extern "C" fn read_value_list(
    data: *const ::core::ffi::c_char,
    data_size: size_t,
    offset: uint32_t,
    out_type: D3D_SHADER_VARIABLE_TYPE,
    out_base: ::core::ffi::c_uint,
    out_size: ::core::ffi::c_uint,
    out_data: *mut ::core::ffi::c_void,
) -> BOOL {
    let mut t: uint32_t = 0;
    let mut value: uint32_t = 0;
    let mut count: uint32_t = 0;
    let mut type_flags: uint32_t = 0;
    let mut in_type: D3D_SHADER_VARIABLE_TYPE = D3D_SVT_VOID;
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null();
    let mut i: ::core::ffi::c_uint = 0;

    if (offset as size_t) >= data_size
        || require_space(
            offset as size_t,
            1 as size_t,
            ::core::mem::size_of::<uint32_t>() as size_t,
            data_size,
        ) == 0
    {
        WARN!(
            b"Invalid offset %#x (data size %#Ix).\n\0" as *const u8 as *const ::core::ffi::c_char,
            offset,
            data_size,
        );
        return (FALSE) as BOOL;
    }

    ptr = data.offset(offset as isize);
    count = read_u32(&raw mut ptr);
    if count != out_size as uint32_t {
        return (FALSE) as BOOL;
    }

    if require_space(
        ptr.offset_from(data) as size_t,
        count as size_t,
        (2 as size_t).wrapping_mul(::core::mem::size_of::<DWORD>() as size_t),
        data_size,
    ) == 0
    {
        WARN!(
            b"Invalid value count %#x (offset %#x, data size %#Ix).\n\0" as *const u8
                as *const ::core::ffi::c_char,
            count,
            offset,
            data_size,
        );
        return (FALSE) as BOOL;
    }

    i = 0;
    while (i as uint32_t) < count {
        let out_idx: ::core::ffi::c_uint = out_base.wrapping_mul(out_size).wrapping_add(i);

        t = read_u32(&raw mut ptr);
        value = read_u32(&raw mut ptr);

        in_type = d3d10_variable_type(t, FALSE as BOOL, &raw mut type_flags);

        match out_type as ::core::ffi::c_uint {
            D3D10_SVT_FLOAT | D3D10_SVT_INT | D3D10_SVT_UINT | D3D10_SVT_UINT8 | D3D10_SVT_BOOL => {
                if d3d10_effect_read_numeric_value(value, in_type, out_type, out_data, out_idx) == 0 {
                    return (FALSE) as BOOL;
                }
            }
            D3D10_SVT_VERTEXSHADER => {
                *(out_data as *mut *mut ::core::ffi::c_void) =
                    &raw mut anonymous_vs as *mut ::core::ffi::c_void;
            }
            D3D10_SVT_PIXELSHADER => {
                *(out_data as *mut *mut ::core::ffi::c_void) =
                    &raw mut anonymous_ps as *mut ::core::ffi::c_void;
            }
            D3D10_SVT_GEOMETRYSHADER => {
                *(out_data as *mut *mut ::core::ffi::c_void) =
                    &raw mut anonymous_gs as *mut ::core::ffi::c_void;
            }
            D3D10_SVT_TEXTURE => {
                *(out_data as *mut *mut ::core::ffi::c_void) =
                    &raw mut null_shader_resource_variable as *mut ::core::ffi::c_void;
            }
            D3D10_SVT_DEPTHSTENCIL => {
                *(out_data as *mut *mut ::core::ffi::c_void) =
                    &raw mut null_depth_stencil_variable as *mut ::core::ffi::c_void;
            }
            D3D10_SVT_BLEND => {
                *(out_data as *mut *mut ::core::ffi::c_void) =
                    &raw mut null_blend_variable as *mut ::core::ffi::c_void;
            }
            _ => {
                FIXME!(
                    b"Unhandled out_type %#x.\n\0" as *const u8 as *const ::core::ffi::c_char,
                    out_type as ::core::ffi::c_uint,
                );
                return (FALSE) as BOOL;
            }
        }
        i = i.wrapping_add(1);
    }

    (TRUE as i32)
}
unsafe extern "C" fn is_object_property(property_info: *const d3d10_effect_state_property_info) -> BOOL {
    match (*property_info).type_ {
        D3D10_SVT_RASTERIZER
        | D3D10_SVT_DEPTHSTENCIL
        | D3D10_SVT_BLEND
        | D3D10_SVT_RENDERTARGETVIEW
        | D3D10_SVT_DEPTHSTENCILVIEW
        | D3D10_SVT_VERTEXSHADER
        | D3D10_SVT_PIXELSHADER
        | D3D10_SVT_GEOMETRYSHADER
        | D3D10_SVT_TEXTURE => (TRUE as i32),
        _ => (FALSE as i32),
    }
}
unsafe extern "C" fn is_object_property_type_matching(property_info: *const d3d10_effect_state_property_info, v: *const d3d10_effect_variable) -> BOOL {
    if (*property_info).type_ as ::core::ffi::c_uint == (*(*v).type_).basetype as ::core::ffi::c_uint {
        return (TRUE) as BOOL;
    }
    match (*(*v).type_).basetype as ::core::ffi::c_uint {
        D3D10_SVT_TEXTURE1D
        | D3D10_SVT_TEXTURE1DARRAY
        | D3D10_SVT_TEXTURE2D
        | D3D10_SVT_TEXTURE2DARRAY
        | D3D10_SVT_TEXTURE2DMS
        | D3D10_SVT_TEXTURE2DMSARRAY
        | D3D10_SVT_TEXTURE3D
        | D3D10_SVT_TEXTURECUBE => {
            if (*property_info).type_ as ::core::ffi::c_uint == D3D10_SVT_TEXTURE as ::core::ffi::c_uint {
                return (TRUE) as BOOL;
            }
        }
        _ => {}
    }
    (FALSE as i32)
}
unsafe extern "C" fn parse_fx10_preshader_instr(context: *mut d3d10_preshader_parse_context, offset: *mut u32, ptr: *mut *const core::ffi::c_char, data_size: u32) -> HRESULT {
    let mut op_info: *const preshader_op_info;
    let mut i: u32;
    let mut param_count: u32;
    let mut size: u32;
    let mut ins: preshader_instr = core::mem::zeroed();
    let mut input_count: uint32_t;

    if require_space(*offset as size_t, 2 as size_t, core::mem::size_of::<uint32_t>() as size_t, data_size as size_t) == 0 {
        WARN!(b"Malformed FXLC table, size %u.\n\0".as_ptr() as PCHAR, data_size);
        return E_FAIL;
    }

    *(core::ptr::addr_of_mut!(ins) as *mut uint32_t) = read_u32(ptr);
    input_count = read_u32(ptr);
    *offset = (*offset).wrapping_add((2 as u32).wrapping_mul(core::mem::size_of::<uint32_t>() as u32));

    op_info = d3d10_effect_get_op_info(ins.opcode() as core::ffi::c_int);
    if op_info.is_null() {
        return E_FAIL;
    }

    param_count = input_count.wrapping_add(1 as u32);

    if require_space(*offset as size_t, (3 as u32).wrapping_mul(param_count) as size_t, core::mem::size_of::<uint32_t>() as size_t, data_size as size_t) == 0 {
        WARN!(b"Malformed FXLC table, opcode %#x.\n\0".as_ptr() as PCHAR, ins.opcode() as u32);
        return E_FAIL;
    }
    *offset = (*offset).wrapping_add((3 as u32).wrapping_mul(param_count).wrapping_mul(core::mem::size_of::<uint32_t>() as u32));

    i = 0 as u32;
    while i < param_count {
        let mut flags: uint32_t;
        let mut regt: uint32_t;
        let mut param_offset: uint32_t;

        flags = read_u32(ptr);
        if flags != 0 {
            FIXME!(b"Argument flags are not supported %#x.\n\0".as_ptr() as PCHAR, flags);
            return E_UNEXPECTED;
        }

        regt = read_u32(ptr);
        param_offset = read_u32(ptr);

        match (regt) as i32 {
            D3D10_REG_TABLE_CONSTANTS | D3D10_REG_TABLE_CB | D3D10_REG_TABLE_RESULT | D3D10_REG_TABLE_TEMP => {
                let comp: u32 = if (ins.scalar() as u32) != 0 && i == 0 as u32 {
                    1 as u32
                } else {
                    ins.comp_count() as u32
                };
                size = param_offset.wrapping_add(comp);
                (*context).table_sizes[regt as usize] = max!((*context).table_sizes[regt as usize], size);
            }
            _ => {
                FIXME!(b"Unexpected register table index %u.\n\0".as_ptr() as PCHAR, regt);
            }
        }

        i = i.wrapping_add(1);
    }

    S_OK
}
unsafe extern "C" fn parse_fx10_fxlc(ctx: *mut ::core::ffi::c_void, data: *const ::core::ffi::c_char, data_size: ::core::ffi::c_uint) -> HRESULT {
    let context: *mut d3d10_preshader_parse_context = ctx as *mut d3d10_preshader_parse_context;
    let p: *mut d3d10_effect_preshader = (*context).preshader;
    let mut i: ::core::ffi::c_uint = 0;
    let mut offset: ::core::ffi::c_uint = 4;
    let mut ins_count: uint32_t;
    let mut ptr: *const ::core::ffi::c_char;
    let mut hr: HRESULT;

    if data_size % (::core::mem::size_of::<uint32_t>() as ::core::ffi::c_uint) != 0 {
        WARN!(b"FXLC size misaligned %u.\n\0".as_ptr() as *const ::core::ffi::c_char, data_size);
        return E_FAIL;
    }

    hr = D3DCreateBlob(data_size as SIZE_T, core::ptr::addr_of_mut!((*p).code));
    if hr < 0 {
        return hr;
    }
    memcpy(
        ID3D10Blob_GetBufferPointer((*p).code),
        data as *const ::core::ffi::c_void,
        data_size as usize,
    );

    ptr = data;
    ins_count = read_u32(core::ptr::addr_of_mut!(ptr));

    while i < ins_count {
        hr = parse_fx10_preshader_instr(context, core::ptr::addr_of_mut!(offset), core::ptr::addr_of_mut!(ptr), data_size);
        if hr < 0 {
            WARN!(b"Failed to parse instruction %u.\n\0".as_ptr() as *const ::core::ffi::c_char, i);
            return hr;
        }
        i = i.wrapping_add(1);
    }

    hr = d3d10_reg_table_allocate(
        core::ptr::addr_of_mut!((*p).reg_tables[(D3D10_REG_TABLE_RESULT) as usize]),
        (*context).table_sizes[(D3D10_REG_TABLE_RESULT) as usize],
    );
    if hr < 0 {
        return hr;
    }
    hr = d3d10_reg_table_allocate(
        core::ptr::addr_of_mut!((*p).reg_tables[(D3D10_REG_TABLE_TEMP) as usize]),
        (*context).table_sizes[(D3D10_REG_TABLE_TEMP) as usize],
    );
    if hr < 0 {
        return hr;
    }

    S_OK
}
unsafe extern "C" fn parse_fx10_cli4(ctx: *mut ::core::ffi::c_void, data: *const ::core::ffi::c_char, data_size: ::core::ffi::c_uint) -> HRESULT {
    let context: *mut d3d10_preshader_parse_context = ctx as *mut d3d10_preshader_parse_context;
    let p: *mut d3d10_effect_preshader = (*context).preshader;
    let table: *mut d3d10_reg_table = core::ptr::addr_of_mut!((*p).reg_tables[D3D10_REG_TABLE_CONSTANTS as usize]);
    let mut ptr: *const ::core::ffi::c_char = data;
    let mut count: uint32_t;
    let mut hr: HRESULT;

    if (data_size as usize) < core::mem::size_of::<DWORD>() {
        WARN!("Invalid CLI4 chunk size %u.\n", data_size);
        return E_FAIL;
    }

    count = read_u32(core::ptr::addr_of_mut!(ptr));

    if require_space(
        4 as size_t,
        count as size_t,
        core::mem::size_of::<::core::ffi::c_float>() as size_t,
        data_size as size_t,
    ) == 0
    {
        WARN!("Invalid constant table size %u.\n", data_size);
        return E_FAIL;
    }

    hr = d3d10_reg_table_allocate(table, count as ::core::ffi::c_uint);
    if hr < 0 {
        return hr;
    }

    memcpy(
        (*table).__bindgen_anon_1.f as *mut ::core::ffi::c_void,
        ptr as *const ::core::ffi::c_void,
        ((*table).count as size_t).wrapping_mul(core::mem::size_of::<::core::ffi::c_float>() as size_t),
    );

    return S_OK;
}
unsafe extern "C" fn parse_fx10_ctab(ctx: *mut core::ffi::c_void, data: *const core::ffi::c_char, data_size: core::ffi::c_uint) -> HRESULT {
    #[repr(C)]
    struct ctab_header {
        size: u32,
        creator: u32,
        version: u32,
        constants: u32,
        constantinfo: u32,
        flags: u32,
        target: u32,
    }
    #[repr(C)]
    struct ctab_const_info {
        name: u32,
        register_set: u16,
        register_index: u16,
        register_count: u16,
        reserved: u16,
        typeinfo: u32,
        default_value: u32,
    }

    let context: *mut d3d10_preshader_parse_context = ctx as *mut d3d10_preshader_parse_context;
    let p: *mut d3d10_effect_preshader = (*context).preshader;
    let mut header: ctab_header = ctab_header {
        size: 0,
        creator: 0,
        version: 0,
        constants: 0,
        constantinfo: 0,
        flags: 0,
        target: 0,
    };
    let mut info: *mut ctab_const_info = core::ptr::null_mut();
    let mut i: core::ffi::c_uint;
    let mut cb_reg_count: core::ffi::c_uint = 0;
    let mut ptr: *const core::ffi::c_char = data;
    let mut name: *const core::ffi::c_char = core::ptr::null();
    let mut name_len: size_t = 0;
    let mut hr: HRESULT = 0;

    if (data_size as usize) < core::mem::size_of::<ctab_header>() {
        WARN!("Invalid constant table size %u.\n", data_size);
        return E_FAIL;
    }

    header.size = read_u32(core::ptr::addr_of_mut!(ptr));
    header.creator = read_u32(core::ptr::addr_of_mut!(ptr));
    header.version = read_u32(core::ptr::addr_of_mut!(ptr));
    header.constants = read_u32(core::ptr::addr_of_mut!(ptr));
    header.constantinfo = read_u32(core::ptr::addr_of_mut!(ptr));
    header.flags = read_u32(core::ptr::addr_of_mut!(ptr));
    header.target = read_u32(core::ptr::addr_of_mut!(ptr));

    if require_space(
        header.constantinfo as size_t,
        header.constants as size_t,
        core::mem::size_of::<ctab_const_info>() as size_t,
        data_size as size_t,
    ) == 0
    {
        WARN!("Invalid constant info section offset %#x.\n", header.constantinfo);
        return E_FAIL;
    }

    (*p).vars_count = header.constants as core::ffi::c_uint;

    (*p).vars = calloc(
        ((*p).vars_count as size_t) as _,
        (core::mem::size_of::<d3d10_ctab_var>() as size_t) as _,
    ) as *mut d3d10_ctab_var;
    if (*p).vars.is_null() {
        return E_OUTOFMEMORY;
    }

    info = data.add(header.constantinfo as usize) as *mut ctab_const_info;
    i = 0;
    while i < (*p).vars_count {
        if fx10_get_string(
            data,
            data_size as size_t,
            (*info).name,
            core::ptr::addr_of_mut!(name),
            core::ptr::addr_of_mut!(name_len),
        ) == 0
        {
            return E_FAIL;
        }

        let v = d3d10_effect_get_variable_by_name((*context).effect, name);
        (*(*p).vars.add(i as usize)).v = v;
        if v.is_null() {
            WARN!("Couldn't find variable %s.\n", debugstr_a(name));
            return E_FAIL;
        }

        /* 4 components per register */
        (*(*p).vars.add(i as usize)).offset = (*info).register_index as core::ffi::c_uint * 4;
        (*(*p).vars.add(i as usize)).length = (*info).register_count as core::ffi::c_uint * 4;

        let reg_end: core::ffi::c_uint = (*info).register_index as core::ffi::c_uint + (*info).register_count as core::ffi::c_uint;
        cb_reg_count = max!(cb_reg_count, reg_end);

        i = i.wrapping_add(1);
        info = info.add(1);
    }

    /* Allocate contiguous "constant buffer" for all referenced variables. */
    hr = d3d10_reg_table_allocate(
        (*p).reg_tables.as_mut_ptr().add(D3D10_REG_TABLE_CB as usize),
        cb_reg_count * 4,
    );
    if hr < 0 {
        WARN!("Failed to allocate variables buffer.\n");
        return hr;
    }

    return S_OK;
}
unsafe extern "C" fn fxlvm_chunk_handler(section: *const vkd3d_shader_dxbc_section_desc, ctx: *mut d3d10_preshader_parse_context) -> HRESULT {
    let data: *const core::ffi::c_char = (*section).data.code as *const core::ffi::c_char;
    let data_size: size_t = (*section).data.size;
    let tag: uint32_t = (*section).tag;

    match tag {
        TAG_FXLC => {
            return parse_fx10_fxlc(ctx as *mut core::ffi::c_void, data, data_size as core::ffi::c_uint);
        }
        TAG_CLI4 => {
            return parse_fx10_cli4(ctx as *mut core::ffi::c_void, data, data_size as core::ffi::c_uint);
        }
        TAG_CTAB => {
            return parse_fx10_ctab(ctx as *mut core::ffi::c_void, data, data_size as core::ffi::c_uint);
        }
        _ => {
            let _ = debugstr_fourcc(tag as core::ffi::c_uint);
            return S_OK;
        }
    }
}
unsafe extern "C" fn parse_fx10_preshader(data: *const core::ffi::c_char, data_size: size_t, effect: *mut d3d10_effect, preshader: *mut d3d10_effect_preshader) -> HRESULT {
    let dxbc = vkd3d_shader_code { code: data as *const core::ffi::c_void, size: data_size };
    let mut section: *const vkd3d_shader_dxbc_section_desc;
    let mut context: d3d10_preshader_parse_context = core::mem::zeroed();
    let mut dxbc_desc: vkd3d_shader_dxbc_desc = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;
    let mut i: core::ffi::c_uint;
    let mut ret: core::ffi::c_int;

    memset(preshader as *mut core::ffi::c_void, 0, core::mem::size_of::<d3d10_effect_preshader>() as size_t);
    memset(&raw mut context as *mut core::ffi::c_void, 0, core::mem::size_of::<d3d10_preshader_parse_context>() as size_t);
    context.preshader = preshader;
    context.effect = effect;

    ret = vkd3d_shader_parse_dxbc(&raw const dxbc, 0, &raw mut dxbc_desc, core::ptr::null_mut());
    if ret < 0 {
        WARN!(b"Failed to parse DXBC, ret %d.\n\0".as_ptr() as PCHAR, ret);
        return E_FAIL;
    }

    i = 0;
    while i < dxbc_desc.section_count as core::ffi::c_uint {
        section = dxbc_desc.sections.offset(i as isize);
        hr = fxlvm_chunk_handler(section, &raw mut context);
        if hr < 0 {
            break;
        }
        i = i.wrapping_add(1);
    }

    vkd3d_shader_free_dxbc(&raw mut dxbc_desc);

    if context.table_sizes[D3D10_REG_TABLE_CONSTANTS as usize]
        > (*preshader).reg_tables[D3D10_REG_TABLE_CONSTANTS as usize].count
    {
        WARN!(b"Expression references out of bounds literal constant.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    if context.table_sizes[D3D10_REG_TABLE_CB as usize]
        > (*preshader).reg_tables[D3D10_REG_TABLE_CB as usize].count
    {
        WARN!(b"Expression references out of bounds variable.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    hr
}
unsafe extern "C" fn d3d10_effect_add_prop_dependency(d: *mut d3d10_effect_prop_dependencies, dep: *const d3d10_effect_prop_dependency) -> HRESULT {
    if d3d_array_reserve(core::ptr::addr_of_mut!((*d).entries) as *mut *mut core::ffi::c_void, core::ptr::addr_of_mut!((*d).capacity), (*d).count + 1, core::mem::size_of::<d3d10_effect_prop_dependency>() as SIZE_T) == 0 {
        return E_OUTOFMEMORY;
    }

    let idx = (*d).count;
    (*d).count += 1;
    // C `d->entries[d->count++] = *dep;` -- a struct copy into the freshly reserved slot.
    (*d).entries.add(idx as usize).write(core::ptr::read(dep));

    S_OK
}
unsafe extern "C" fn parse_fx10_property_assignment(
    data: *const core::ffi::c_char,
    data_size: size_t,
    ptr: *mut *const core::ffi::c_char,
    container_type: d3d10_effect_container_type,
    effect: *mut d3d10_effect,
    container: *mut core::ffi::c_void,
    d: *mut d3d10_effect_prop_dependencies,
) -> HRESULT {
    let mut id: uint32_t;
    let mut idx: uint32_t;
    let mut variable_idx: uint32_t = 0;
    let mut operation: uint32_t;
    let mut value_offset: uint32_t;
    let mut sodecl_offset: uint32_t = 0;
    let mut property_info: *const d3d10_effect_state_property_info;
    let mut dep: d3d10_effect_prop_dependency = core::mem::zeroed();
    let mut variable: *mut d3d10_effect_variable = core::ptr::null_mut();
    let mut code_offset: uint32_t = 0;
    let mut blob_size: uint32_t = 0;
    let mut data_ptr: *const core::ffi::c_char = core::ptr::null();
    let mut name: *const core::ffi::c_char = core::ptr::null();
    let mut dst_index: *mut core::ffi::c_uint;
    let mut name_len: size_t = 0;
    let mut hr: HRESULT = 0;
    let mut dst: *mut core::ffi::c_void;

    id = read_u32(ptr);
    idx = read_u32(ptr);
    operation = read_u32(ptr);
    value_offset = read_u32(ptr);

    if id as usize >= ARRAY_SIZE!(property_infos) as usize {
        return E_FAIL;
    }
    property_info = (&raw const property_infos as *const d3d10_effect_state_property_info)
        .offset(id as isize);

    if (*property_info).container_type as core::ffi::c_uint != container_type as core::ffi::c_uint {
        ERR!(b"Invalid container type %#x for property %#x.\n\0".as_ptr() as *const core::ffi::c_char,
            container_type as core::ffi::c_uint, id);
        return E_FAIL;
    }

    if idx >= (*property_info).count as uint32_t {
        ERR!(b"Invalid index %#x for property %#x.\n\0".as_ptr() as *const core::ffi::c_char,
            idx, id);
        return E_FAIL;
    }

    if (*property_info).offset as core::ffi::c_uint == !(0) {
        ERR!(b"Unsupported property %#x.\n\0".as_ptr() as *const core::ffi::c_char, id);
        return E_NOTIMPL;
    }

    dst = (container as *mut core::ffi::c_char).offset((*property_info).offset as isize)
        as *mut core::ffi::c_void;
    dst_index = (container as *mut core::ffi::c_char)
        .offset((*property_info).index_offset as isize) as *mut core::ffi::c_uint;

    match operation {
        D3D10_EOO_CONST => {
            if read_value_list(data, data_size, value_offset, (*property_info).type_,
                idx as core::ffi::c_uint, (*property_info).size as core::ffi::c_uint, dst) == 0
            {
                ERR!(b"Failed to read values for property %#x.\n\0".as_ptr() as *const core::ffi::c_char,
                    id);
                return E_FAIL;
            }
        }
        D3D10_EOO_VAR => {
            if fx10_get_string(data, data_size, value_offset, &raw mut name, &raw mut name_len) == 0
            {
                WARN!(b"Failed to get variable name.\n\0".as_ptr() as *const core::ffi::c_char);
                return E_FAIL;
            }

            variable = d3d10_effect_get_variable_by_name(effect, name);
            if variable.is_null() {
                WARN!(b"Couldn't find variable %s.\n\0".as_ptr() as *const core::ffi::c_char,
                    debugstr_a(name));
                return E_FAIL;
            }

            if is_object_property(property_info) != 0 {
                if (*(*variable).type_).element_count != 0 {
                    WARN!(b"Unexpected array variable value %s.\n\0".as_ptr() as *const core::ffi::c_char,
                        debugstr_a(name));
                    return E_FAIL;
                }

                if is_object_property_type_matching(property_info, variable) == 0 {
                    WARN!(b"Object type mismatch. Variable type %#x, property type %#x.\n\0".as_ptr()
                        as *const core::ffi::c_char,
                        (*(*variable).type_).basetype as core::ffi::c_uint,
                        (*property_info).type_ as core::ffi::c_uint);
                    return E_FAIL;
                }

                *(dst as *mut *mut core::ffi::c_void).offset(idx as isize) =
                    variable as *mut core::ffi::c_void;
            } else {
                if ((*property_info).size as usize).wrapping_mul(core::mem::size_of::<core::ffi::c_float>())
                    > (*(*variable).type_).size_unpacked as usize
                {
                    WARN!(b"Mismatching variable size %u, property size %u.\n\0".as_ptr()
                        as *const core::ffi::c_char,
                        (*(*variable).type_).size_unpacked, (*property_info).size);
                    return E_FAIL;
                }

                dep.id = id;
                dep.idx = idx;
                dep.operation = operation;
                dep.__bindgen_anon_1.var.v = variable;
                dep.__bindgen_anon_1.var.offset = 0;

                return d3d10_effect_add_prop_dependency(d, &raw const dep);
            }
        }
        D3D10_EOO_CONST_INDEX => {
            if value_offset as size_t >= data_size
                || require_space(value_offset as size_t, 2 as size_t,
                    core::mem::size_of::<DWORD>() as size_t, data_size) == 0
            {
                WARN!(b"Invalid offset %#x (data size %#Ix).\n\0".as_ptr() as *const core::ffi::c_char,
                    value_offset, data_size);
                return E_FAIL;
            }
            data_ptr = data.offset(value_offset as isize);
            value_offset = read_u32(&raw mut data_ptr);
            variable_idx = read_u32(&raw mut data_ptr);

            if fx10_get_string(data, data_size, value_offset, &raw mut name, &raw mut name_len) == 0
            {
                WARN!(b"Failed to get variable name.\n\0".as_ptr() as *const core::ffi::c_char);
                return E_FAIL;
            }

            variable = d3d10_effect_get_variable_by_name(effect, name);
            if variable.is_null() {
                WARN!(b"Couldn't find variable %s.\n\0".as_ptr() as *const core::ffi::c_char,
                    debugstr_a(name));
                return E_FAIL;
            }

            if is_object_property(property_info) != 0 {
                if (*(*variable).type_).element_count == 0
                    || variable_idx >= (*(*variable).type_).element_count as uint32_t
                {
                    WARN!(b"Invalid array size %u.\n\0".as_ptr() as *const core::ffi::c_char,
                        (*(*variable).type_).element_count);
                    return E_FAIL;
                }

                if is_object_property_type_matching(property_info, variable) == 0 {
                    WARN!(b"Object type mismatch. Variable type %#x, property type %#x.\n\0".as_ptr()
                        as *const core::ffi::c_char,
                        (*(*variable).type_).basetype as core::ffi::c_uint,
                        (*property_info).type_ as core::ffi::c_uint);
                    return E_FAIL;
                }

                match (*property_info).type_ as core::ffi::c_uint {
                    D3D10_SVT_VERTEXSHADER | D3D10_SVT_PIXELSHADER | D3D10_SVT_GEOMETRYSHADER => {
                        *(dst as *mut *mut core::ffi::c_void).offset(idx as isize) =
                            variable as *mut core::ffi::c_void;
                        *dst_index = variable_idx;
                    }
                    _ => {
                        *(dst as *mut *mut core::ffi::c_void).offset(idx as isize) =
                            (*variable).elements.offset(variable_idx as isize)
                                as *mut d3d10_effect_variable as *mut core::ffi::c_void;
                    }
                }
            } else {
                let offset: core::ffi::c_uint = (variable_idx as usize)
                    .wrapping_mul(core::mem::size_of::<core::ffi::c_float>()) as core::ffi::c_uint;

                if offset >= (*(*variable).type_).size_unpacked
                    || ((*(*variable).type_).size_unpacked.wrapping_sub(offset) as usize)
                        < ((*property_info).size as usize)
                            .wrapping_mul(core::mem::size_of::<core::ffi::c_float>())
                {
                    WARN!(b"Invalid numeric variable data offset %u.\n\0".as_ptr() as *const core::ffi::c_char,
                        variable_idx);
                    return E_FAIL;
                }

                dep.id = id;
                dep.idx = idx;
                dep.operation = operation;
                dep.__bindgen_anon_1.var.v = variable;
                dep.__bindgen_anon_1.var.offset = offset;

                return d3d10_effect_add_prop_dependency(d, &raw const dep);
            }
        }
        D3D10_EOO_INDEX_EXPRESSION => {
            if value_offset as size_t >= data_size
                || require_space(value_offset as size_t, 2 as size_t,
                    core::mem::size_of::<DWORD>() as size_t, data_size) == 0
            {
                WARN!(b"Invalid offset %#x (data size %#Ix).\n\0".as_ptr() as *const core::ffi::c_char,
                    value_offset, data_size);
                return E_FAIL;
            }

            data_ptr = data.offset(value_offset as isize);
            value_offset = read_u32(&raw mut data_ptr);
            code_offset = read_u32(&raw mut data_ptr);

            if fx10_get_string(data, data_size, value_offset, &raw mut name, &raw mut name_len) == 0
            {
                WARN!(b"Failed to get variable name.\n\0".as_ptr() as *const core::ffi::c_char);
                return E_FAIL;
            }

            variable = d3d10_effect_get_variable_by_name(effect, name);
            if variable.is_null() {
                WARN!(b"Couldn't find variable %s.\n\0".as_ptr() as *const core::ffi::c_char,
                    debugstr_a(name));
                return E_FAIL;
            }

            if (*(*variable).type_).element_count == 0 {
                WARN!(b"Expected array variable.\n\0".as_ptr() as *const core::ffi::c_char);
                return E_FAIL;
            }

            if is_object_property(property_info) == 0 {
                WARN!(b"Expected object type property used with indexed expression.\n\0".as_ptr()
                    as *const core::ffi::c_char);
                return E_FAIL;
            }

            if code_offset as size_t >= data_size
                || require_space(code_offset as size_t, 1 as size_t,
                    core::mem::size_of::<DWORD>() as size_t, data_size) == 0
            {
                WARN!(b"Invalid offset %#x (data size %#Ix).\n\0".as_ptr() as *const core::ffi::c_char,
                    value_offset, data_size);
                return E_FAIL;
            }

            data_ptr = data.offset(code_offset as isize);
            blob_size = read_u32(&raw mut data_ptr);

            if require_space(code_offset as size_t, 1 as size_t,
                (core::mem::size_of::<uint32_t>() as size_t).wrapping_add(blob_size as size_t), data_size) == 0
            {
                WARN!(b"Invalid offset %#x (data size %#Ix).\n\0".as_ptr() as *const core::ffi::c_char,
                    code_offset, data_size);
                return E_FAIL;
            }

            dep.id = id;
            dep.idx = idx;
            dep.operation = operation;
            dep.__bindgen_anon_1.index_expr.v = variable;
            hr = parse_fx10_preshader(data_ptr, blob_size as size_t, effect,
                &raw mut dep.__bindgen_anon_1.index_expr.index);
            if hr < 0 {
                WARN!(b"Failed to parse preshader, hr %#lx.\n\0".as_ptr() as *const core::ffi::c_char, hr);
                return hr;
            }

            return d3d10_effect_add_prop_dependency(d, &raw const dep);
        }
        D3D10_EOO_VALUE_EXPRESSION => {
            if value_offset as size_t >= data_size
                || require_space(value_offset as size_t, 1 as size_t,
                    core::mem::size_of::<uint32_t>() as size_t, data_size) == 0
            {
                WARN!(b"Invalid offset %#x (data size %#Ix).\n\0".as_ptr() as *const core::ffi::c_char,
                    value_offset, data_size);
                return E_FAIL;
            }

            data_ptr = data.offset(value_offset as isize);
            blob_size = read_u32(&raw mut data_ptr);

            if require_space(value_offset as size_t, 1 as size_t,
                (core::mem::size_of::<uint32_t>() as size_t).wrapping_add(blob_size as size_t), data_size) == 0
            {
                WARN!(b"Invalid offset %#x (data size %#Ix).\n\0".as_ptr() as *const core::ffi::c_char,
                    value_offset, data_size);
                return E_FAIL;
            }

            dep.id = id;
            dep.idx = idx;
            dep.operation = operation;
            hr = parse_fx10_preshader(data_ptr, blob_size as size_t, effect,
                &raw mut dep.__bindgen_anon_1.value_expr.value);
            if hr < 0 {
                WARN!(b"Failed to parse preshader, hr %#lx.\n\0".as_ptr() as *const core::ffi::c_char, hr);
                return hr;
            }

            return d3d10_effect_add_prop_dependency(d, &raw const dep);
        }
        D3D10_EOO_ANONYMOUS_SHADER => {
            if (*effect).anonymous_shader_current >= (*effect).anonymous_shader_count {
                ERR!(b"Anonymous shader count is wrong!\n\0".as_ptr() as *const core::ffi::c_char);
                return E_FAIL;
            }

            if value_offset as size_t >= data_size
                || require_space(value_offset as size_t, 2 as size_t,
                    core::mem::size_of::<DWORD>() as size_t, data_size) == 0
            {
                WARN!(b"Invalid offset %#x (data size %#Ix).\n\0".as_ptr() as *const core::ffi::c_char,
                    value_offset, data_size);
                return E_FAIL;
            }
            data_ptr = data.offset(value_offset as isize);
            value_offset = read_u32(&raw mut data_ptr);
            sodecl_offset = read_u32(&raw mut data_ptr);

            hr = parse_fx10_anonymous_shader(effect, (*property_info).type_,
                (*effect).anonymous_shaders.offset((*effect).anonymous_shader_current as isize)
                    as *mut d3d10_effect_anonymous_shader);
            if hr < 0 {
                return hr;
            }

            variable = &raw mut (*(*effect).anonymous_shaders.offset((*effect).anonymous_shader_current as isize))
                .shader;
            (*effect).anonymous_shader_current = (*effect).anonymous_shader_current.wrapping_add(1);

            if sodecl_offset != 0 {
                if fx10_copy_string(data, data_size, sodecl_offset as DWORD,
                    &raw mut (*variable).u.shader.stream_output_declaration) == 0
                {
                    ERR!(b"Failed to copy stream output declaration.\n\0".as_ptr() as *const core::ffi::c_char);
                    return E_FAIL;
                }
            }

            match (*property_info).type_ as core::ffi::c_uint {
                D3D10_SVT_VERTEXSHADER | D3D10_SVT_PIXELSHADER | D3D10_SVT_GEOMETRYSHADER => {
                    hr = parse_fx10_shader(data, data_size, value_offset, variable);
                    if hr < 0 {
                        return hr;
                    }
                }
                _ => {
                    WARN!(b"Unexpected shader type %#x.\n\0".as_ptr() as *const core::ffi::c_char,
                        (*property_info).type_ as core::ffi::c_uint);
                    return E_FAIL;
                }
            }

            *(dst as *mut *mut core::ffi::c_void).offset(idx as isize) =
                variable as *mut core::ffi::c_void;
        }
        _ => {
            FIXME!(b"Unhandled operation %#x.\n\0".as_ptr() as *const core::ffi::c_char, operation);
            return E_FAIL;
        }
    }

    return S_OK;
}
unsafe extern "C" fn parse_fx10_pass(data: *const core::ffi::c_char, data_size: size_t, ptr: *mut *const core::ffi::c_char, p: *mut d3d10_effect_pass) -> HRESULT {
    let mut offset: u32;
    let mut object_count: u32;
    let mut i: core::ffi::c_uint;
    let mut hr: HRESULT;

    offset = read_u32(ptr);

    if fx10_copy_string(data, data_size, offset, core::ptr::addr_of_mut!((*p).name)) == 0 {
        ERR!(b"Failed to copy name.\n\0".as_ptr() as *const core::ffi::c_char);
        return E_OUTOFMEMORY;
    }

    object_count = read_u32(ptr);

    (*p).annotations.count = read_u32(ptr);

    hr = parse_fx10_annotations(data, data_size, ptr, (*(*p).technique).effect,
            core::ptr::addr_of_mut!((*p).annotations));
    if hr < 0
    {
        ERR!(b"Failed to parse pass annotations, hr %#lx.\n\0".as_ptr() as *const core::ffi::c_char, hr);
        return hr;
    }

    (*p).vs.shader = core::ptr::addr_of_mut!(null_shader_variable);
    (*p).ps.shader = core::ptr::addr_of_mut!(null_shader_variable);
    (*p).gs.shader = core::ptr::addr_of_mut!(null_shader_variable);

    i = 0;
    while i < object_count {
        hr = parse_fx10_property_assignment(data, data_size, ptr,
                D3D10_C_PASS, (*(*p).technique).effect, p as *mut core::ffi::c_void, core::ptr::addr_of_mut!((*p).dependencies));
        if hr < 0 {
            WARN!(b"Failed to parse pass assignment %u, hr %#lx.\n\0".as_ptr() as *const core::ffi::c_char, i, hr);
            return hr;
        }
        i = i.wrapping_add(1);
    }

    hr
}
unsafe extern "C" fn parse_fx10_technique(data: *const core::ffi::c_char, data_size: size_t, ptr: *mut *const core::ffi::c_char, t: *mut d3d10_effect_technique) -> HRESULT {
    let mut i: core::ffi::c_uint = 0;
    let mut offset: uint32_t;
    let mut hr: HRESULT;

    offset = read_u32(ptr);

    if fx10_copy_string(data, data_size, offset as DWORD, core::ptr::addr_of_mut!((*t).name)) == 0 {
        ERR!("Failed to copy name.\n");
        return E_OUTOFMEMORY;
    }

    (*t).pass_count = read_u32(ptr);

    (*t).annotations.count = read_u32(ptr);

    hr = parse_fx10_annotations(data, data_size, ptr, (*t).effect, core::ptr::addr_of_mut!((*t).annotations));
    if hr < 0 {
        ERR!("Failed to parse technique annotations, hr %#lx.\n", hr);
        return hr;
    }

    (*t).passes = calloc(((*t).pass_count as size_t) as _, (core::mem::size_of::<d3d10_effect_pass>() as size_t) as _) as *mut d3d10_effect_pass;
    if (*t).passes.is_null() {
        ERR!("Failed to allocate passes memory\n");
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < (*t).pass_count {
        let p: *mut d3d10_effect_pass = (*t).passes.add(i as usize);

        (*p).ID3D10EffectPass_iface.lpVtbl = &d3d10_effect_pass_vtbl;
        (*p).technique = t;

        hr = parse_fx10_pass(data, data_size, ptr, p);
        if hr < 0 {
            return hr;
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}
unsafe extern "C" fn parse_fx10_set_default_numeric_value(ptr: *mut *const core::ffi::c_char, v: *mut d3d10_effect_variable) {
    let mut dst: *mut f32 = (*(*v).buffer).u.buffer.local_buffer.offset((*v).buffer_offset as isize) as *mut f32;
    let mut src: *mut f32;
    let col_major: BOOL = ((*(*v).type_).type_class as core::ffi::c_uint == D3D10_SVC_MATRIX_COLUMNS) as BOOL;
    let mut col_count: core::ffi::c_uint = (*(*v).type_).column_count;
    let mut col: core::ffi::c_uint;
    let mut row_count: core::ffi::c_uint = (*(*v).type_).row_count;
    let mut row: core::ffi::c_uint;

    src = *ptr as *mut f32;

    if col_major != 0 {
        col = 0;
        while col < col_count {
            row = 0;
            while row < row_count {
                *dst.offset(row as isize) = *src.offset(row.wrapping_mul(col_count).wrapping_add(col) as isize);
                row = row.wrapping_add(1);
            }
            dst = dst.offset(4 as isize);
            col = col.wrapping_add(1);
        }
    } else {
        row = 0;
        while row < row_count {
            memcpy(
                dst as *mut core::ffi::c_void,
                src as *const core::ffi::c_void,
                (col_count as usize).wrapping_mul(core::mem::size_of::<f32>()),
            );
            src = src.offset(col_count as isize);
            dst = dst.offset(4 as isize);
            row = row.wrapping_add(1);
        }
    }

    *ptr = (*ptr).offset(
        (col_count.wrapping_mul(row_count) as usize).wrapping_mul(core::mem::size_of::<f32>()) as isize,
    );
}
unsafe extern "C" fn parse_fx10_default_value(ptr: *mut *const core::ffi::c_char, var: *mut d3d10_effect_variable) {
    let mut element_count: core::ffi::c_uint = max!((*(*var).type_).element_count, 1);
    let mut i: core::ffi::c_uint = 0;
    let mut m: core::ffi::c_uint = 0;
    let mut v: *mut d3d10_effect_variable = core::ptr::null_mut::<d3d10_effect_variable>();
    i = 0;
    while i < element_count {
        v = d3d10_array_get_element(var, i);
        let tc: core::ffi::c_uint = (*(*v).type_).type_class as core::ffi::c_uint;
        if tc == D3D10_SVC_STRUCT {
            m = 0;
            while m < (*(*v).type_).member_count {
                parse_fx10_default_value(
                    ptr,
                    (*v).members.offset(m as isize) as *mut d3d10_effect_variable,
                );
                m = m.wrapping_add(1);
            }
        } else if tc == D3D10_SVC_SCALAR
            || tc == D3D10_SVC_VECTOR
            || tc == D3D10_SVC_MATRIX_COLUMNS
            || tc == D3D10_SVC_MATRIX_ROWS
        {
            parse_fx10_set_default_numeric_value(ptr, v);
        } else {
            WINE_FIXME!("Unexpected initial value for type %#x.\n", (*(*v).type_).basetype as core::ffi::c_uint);
            return;
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn d3d10_effect_variable_update_buffer_offsets(v: *mut d3d10_effect_variable, offset: ::core::ffi::c_uint) {
    let mut i: ::core::ffi::c_uint = 0;
    while i < (*(*v).type_).member_count {
        d3d10_effect_variable_update_buffer_offsets((*v).members.add(i as usize), offset);
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < (*(*v).type_).element_count {
        d3d10_effect_variable_update_buffer_offsets((*v).elements.add(i as usize), offset);
        i = i.wrapping_add(1);
    }
    (*v).buffer_offset = (*v).buffer_offset.wrapping_add(offset);
}
unsafe extern "C" fn parse_fx10_numeric_variable(data: *const core::ffi::c_char, data_size: size_t, ptr: *mut *const core::ffi::c_char, local: BOOL, v: *mut d3d10_effect_variable) -> HRESULT {
    let mut offset: uint32_t;
    let mut flags: uint32_t;
    let mut default_value_offset: uint32_t;
    let mut buffer_offset: uint32_t;
    let mut data_ptr: *const core::ffi::c_char;
    let mut hr: HRESULT;

    hr = parse_fx10_variable_head(data, data_size, ptr, v);
    if hr < 0 {
        return hr;
    }

    offset = read_u32(ptr);

    if fx10_copy_string(data, data_size, offset as DWORD, &raw mut (*v).semantic) == 0 {
        ERR!(b"Failed to copy semantic.\n\0".as_ptr() as PCHAR);
        return E_OUTOFMEMORY;
    }

    buffer_offset = read_u32(ptr);

    default_value_offset = read_u32(ptr);

    flags = read_u32(ptr);

    (*v).flag |= flags;

    d3d10_effect_variable_update_buffer_offsets(v, buffer_offset as ::core::ffi::c_uint);

    if local != 0 {
        if default_value_offset != 0 {
            if require_space(default_value_offset as size_t, 1, (*(*v).type_).size_packed as size_t, data_size) == 0 {
                WARN!(b"Invalid default value offset %#x, variable packed size %u.\n\0".as_ptr() as PCHAR, default_value_offset, (*(*v).type_).size_packed);
                return E_FAIL;
            }

            data_ptr = data.add(default_value_offset as usize);
            parse_fx10_default_value(&raw mut data_ptr, v);
        }

        (*v).annotations.count = read_u32(ptr) as ::core::ffi::c_uint;

        hr = parse_fx10_annotations(data, data_size, ptr, (*v).effect, &raw mut (*v).annotations);
        if hr < 0 {
            ERR!(b"Failed to parse variable annotations, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
            return hr;
        }
    }

    if (*v).flag & D3D10_EFFECT_VARIABLE_EXPLICIT_BIND_POINT != 0 {
        (*v).explicit_bind_point = (*v).buffer_offset as ::core::ffi::c_uint;
    }

    return S_OK;
}
unsafe extern "C" fn create_state_object(v: *mut d3d10_effect_variable) -> HRESULT {
    let device: *mut ID3D10Device = (*(*v).effect).device;
    let mut hr: HRESULT;

    match (*(*v).type_).basetype as ::core::ffi::c_uint {
        D3D10_SVT_DEPTHSTENCIL => {
            hr = ID3D10Device_CreateDepthStencilState(
                device,
                core::ptr::addr_of_mut!((*v).u.state.desc.depth_stencil),
                core::ptr::addr_of_mut!((*v).u.state.object.depth_stencil),
            );
            if hr < 0 {
                return hr;
            }
        }
        D3D10_SVT_BLEND => {
            hr = ID3D10Device_CreateBlendState(
                device,
                core::ptr::addr_of_mut!((*v).u.state.desc.blend),
                core::ptr::addr_of_mut!((*v).u.state.object.blend),
            );
            if hr < 0 {
                return hr;
            }
        }
        D3D10_SVT_RASTERIZER => {
            hr = ID3D10Device_CreateRasterizerState(
                device,
                core::ptr::addr_of_mut!((*v).u.state.desc.rasterizer),
                core::ptr::addr_of_mut!((*v).u.state.object.rasterizer),
            );
            if hr < 0 {
                return hr;
            }
        }
        D3D10_SVT_SAMPLER => {
            hr = ID3D10Device_CreateSamplerState(
                device,
                core::ptr::addr_of_mut!((*v).u.state.desc.sampler.desc),
                core::ptr::addr_of_mut!((*v).u.state.object.sampler),
            );
            if hr < 0 {
                return hr;
            }
        }
        _ => {
            ERR!(
                b"Unhandled variable type %s.\n\0".as_ptr() as PCHAR,
                debug_d3d10_shader_variable_type((*(*v).type_).basetype),
            );
            return E_FAIL;
        }
    }

    return S_OK;
}
unsafe extern "C" fn parse_fx10_object_variable(
    data: *const core::ffi::c_char,
    data_size: size_t,
    ptr: *mut *const core::ffi::c_char,
    shared_type_desc: BOOL,
    v: *mut d3d10_effect_variable,
) -> HRESULT {
    let mut vars: *mut d3d10_effect_var_array = core::ptr::null_mut();
    let mut var: *mut d3d10_effect_variable = core::ptr::null_mut();
    let mut i: core::ffi::c_uint = 0;
    let mut j: core::ffi::c_uint = 0;
    let mut element_count: core::ffi::c_uint;
    let mut hr: HRESULT;
    let mut offset: uint32_t;

    hr = parse_fx10_variable_head(data, data_size, ptr, v);
    if hr < 0 {
        return hr;
    }

    offset = read_u32(ptr);

    if fx10_copy_string(data, data_size, offset as DWORD, core::ptr::addr_of_mut!((*v).semantic)) == 0 {
        ERR!(b"Failed to copy semantic.\n\0".as_ptr() as *const core::ffi::c_char);
        return E_OUTOFMEMORY;
    }

    (*v).explicit_bind_point = read_u32(ptr) as core::ffi::c_uint;

    if shared_type_desc != 0 {
        return S_OK;
    }

    element_count = max!((*(*v).type_).element_count, 1);

    let basetype = (*(*v).type_).basetype as core::ffi::c_uint;

    if basetype == D3D10_SVT_TEXTURE
        || basetype == D3D10_SVT_TEXTURE1D
        || basetype == D3D10_SVT_TEXTURE1DARRAY
        || basetype == D3D10_SVT_TEXTURE2D
        || basetype == D3D10_SVT_TEXTURE2DARRAY
        || basetype == D3D10_SVT_TEXTURE2DMS
        || basetype == D3D10_SVT_TEXTURE2DMSARRAY
        || basetype == D3D10_SVT_TEXTURE3D
        || basetype == D3D10_SVT_TEXTURECUBE
    {
        (*v).u.resource.srv = calloc(
            (element_count as size_t) as _,
            (core::mem::size_of::<*mut ID3D10ShaderResourceView>() as size_t) as _,
        ) as *mut *mut ID3D10ShaderResourceView;
        if (*v).u.resource.srv.is_null() {
            ERR!(b"Failed to allocate shader resource view array memory.\n\0".as_ptr() as *const core::ffi::c_char);
            return E_OUTOFMEMORY;
        }
        (*v).u.resource.parent = (TRUE as i32);

        if !(*v).elements.is_null() {
            i = 0;
            while i < (*(*v).type_).element_count {
                (*(*v).elements.offset(i as isize)).u.resource.srv =
                    (*v).u.resource.srv.offset(i as isize) as *mut *mut ID3D10ShaderResourceView;
                (*(*v).elements.offset(i as isize)).u.resource.parent = (FALSE as i32);
                i = i.wrapping_add(1);
            }
        }
    } else if basetype == D3D10_SVT_RENDERTARGETVIEW
        || basetype == D3D10_SVT_DEPTHSTENCILVIEW
        || basetype == D3D10_SVT_BUFFER
    {
        TRACE!(b"SVT could not have elements.\n\0".as_ptr() as *const core::ffi::c_char);
    } else if basetype == D3D10_SVT_VERTEXSHADER
        || basetype == D3D10_SVT_PIXELSHADER
        || basetype == D3D10_SVT_GEOMETRYSHADER
    {
        TRACE!(
            b"Shader type is %s\n\0".as_ptr() as *const core::ffi::c_char,
            debug_d3d10_shader_variable_type(basetype as _),
        );
        i = 0;
        while i < element_count {
            let mut shader_offset: uint32_t;
            let mut sodecl_offset: uint32_t;

            var = d3d10_array_get_element(v, i);

            shader_offset = read_u32(ptr);

            if ((*(*v).type_).flags & (D3D10_EOT_FLAG_GS_SO as core::ffi::c_uint)) != 0 {
                sodecl_offset = read_u32(ptr);

                if fx10_copy_string(
                    data,
                    data_size,
                    sodecl_offset as DWORD,
                    core::ptr::addr_of_mut!((*var).u.shader.stream_output_declaration),
                ) == 0
                {
                    ERR!(b"Failed to copy stream output declaration.\n\0".as_ptr() as *const core::ffi::c_char);
                    return E_OUTOFMEMORY;
                }
            }

            hr = parse_fx10_shader(data, data_size, shader_offset, var);
            if hr < 0 {
                return hr;
            }
            i = i.wrapping_add(1);
        }
    } else if basetype == D3D10_SVT_DEPTHSTENCIL
        || basetype == D3D10_SVT_BLEND
        || basetype == D3D10_SVT_RASTERIZER
        || basetype == D3D10_SVT_SAMPLER
    {
        let mut storage_info: *const d3d10_effect_state_storage_info = core::ptr::null();

        storage_info = get_storage_info(basetype as D3D_SHADER_VARIABLE_TYPE);
        if storage_info.is_null() {
            FIXME!(b"Failed to get backing store info for type %s.\n\0".as_ptr() as *const core::ffi::c_char);
            return E_FAIL;
        }

        if (*storage_info).size as usize > core::mem::size_of_val(&(*v).u.state.desc) {
            ERR!(b"Invalid storage size %#Ix.\n\0".as_ptr() as *const core::ffi::c_char, (*storage_info).size);
            return E_FAIL;
        }

        if basetype == D3D10_SVT_DEPTHSTENCIL {
            vars = core::ptr::addr_of_mut!((*(*v).effect).ds_states);
        } else if basetype == D3D10_SVT_BLEND {
            vars = core::ptr::addr_of_mut!((*(*v).effect).blend_states);
        } else if basetype == D3D10_SVT_RASTERIZER {
            vars = core::ptr::addr_of_mut!((*(*v).effect).rs_states);
        } else if basetype == D3D10_SVT_SAMPLER {
            vars = core::ptr::addr_of_mut!((*(*v).effect).samplers);
        }

        i = 0;
        while i < element_count {
            let mut prop_count: core::ffi::c_uint;

            var = d3d10_array_get_element(v, i);

            if (*vars).current >= (*vars).count {
                WARN!(b"Wrong variable array size for %#x.\n\0".as_ptr() as *const core::ffi::c_char, basetype);
                return E_FAIL;
            }
            (*var).u.state.index = (*vars).current;
            let fresh38 = (*vars).current;
            (*vars).current = (*vars).current.wrapping_add(1);
            *(*vars).v.offset(fresh38 as isize) = var;

            prop_count = read_u32(ptr) as core::ffi::c_uint;

            memcpy(
                core::ptr::addr_of_mut!((*var).u.state.desc) as *mut core::ffi::c_void,
                (*storage_info).default_state,
                (*storage_info).size as size_t,
            );

            j = 0;
            while j < prop_count {
                hr = parse_fx10_property_assignment(
                    data,
                    data_size,
                    ptr,
                    get_var_container_type(var),
                    (*var).effect,
                    core::ptr::addr_of_mut!((*var).u.state.desc) as *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!((*var).u.state.dependencies),
                );
                if hr < 0 {
                    ERR!(b"Failed to read property list.\n\0".as_ptr() as *const core::ffi::c_char);
                    return hr;
                }
                j = j.wrapping_add(1);
            }

            hr = create_state_object(var);
            if hr < 0 {
                return hr;
            }
            i = i.wrapping_add(1);
        }
    } else {
        FIXME!(b"Unhandled case %s.\n\0".as_ptr() as *const core::ffi::c_char, debug_d3d10_shader_variable_type(basetype as _));
        return E_FAIL;
    }

    (*v).annotations.count = read_u32(ptr) as core::ffi::c_uint;

    hr = parse_fx10_annotations(data, data_size, ptr, (*v).effect, core::ptr::addr_of_mut!((*v).annotations));
    if hr < 0 {
        ERR!(b"Failed to parse variable annotations, hr %#lx.\n\0".as_ptr() as *const core::ffi::c_char, hr);
        return hr;
    }

    return S_OK;
}
unsafe extern "C" fn create_buffer_object(v: *mut d3d10_effect_variable) -> HRESULT {
    let mut buffer_desc: D3D10_BUFFER_DESC = core::mem::zeroed();
    let mut subresource_data: D3D10_SUBRESOURCE_DATA = core::mem::zeroed();
    let mut srv_desc: D3D10_SHADER_RESOURCE_VIEW_DESC = core::mem::zeroed();
    let device: *mut ID3D10Device = (*(*v).effect).device;
    let mut hr: HRESULT;

    buffer_desc.ByteWidth = (*v).data_size as UINT;
    buffer_desc.Usage = D3D10_USAGE_DEFAULT;
    buffer_desc.CPUAccessFlags = 0;
    buffer_desc.MiscFlags = 0;
    if (*(*v).type_).basetype == D3D10_SVT_CBUFFER {
        buffer_desc.BindFlags = D3D10_BIND_CONSTANT_BUFFER;
    } else {
        buffer_desc.BindFlags = D3D10_BIND_SHADER_RESOURCE;
    }

    subresource_data.pSysMem = (*v).u.buffer.local_buffer as *const core::ffi::c_void;
    subresource_data.SysMemPitch = 0;
    subresource_data.SysMemSlicePitch = 0;

    hr = ID3D10Device_CreateBuffer(
        device,
        &mut buffer_desc,
        &mut subresource_data,
        &mut (*v).u.buffer.buffer,
    );
    if hr < 0 {
        return hr;
    }

    if (*(*v).type_).basetype == D3D10_SVT_TBUFFER {
        srv_desc.Format = DXGI_FORMAT_R32G32B32A32_UINT;
        srv_desc.ViewDimension = D3D_SRV_DIMENSION_BUFFER;
        srv_desc.__bindgen_anon_1.Buffer.__bindgen_anon_1.ElementOffset = 0;
        srv_desc.__bindgen_anon_1.Buffer.__bindgen_anon_2.ElementWidth =
            (*(*v).type_).size_unpacked / 16;
        if (*(*v).type_).size_unpacked % 16 != 0 {
            WARN!(b"Unexpected texture buffer size not a multiple of 16.\n\0".as_ptr() as PCHAR);
        }

        hr = ID3D10Device_CreateShaderResourceView(
            device,
            (*v).u.buffer.buffer as *mut ID3D10Resource,
            &mut srv_desc,
            &mut (*v).u.buffer.resource_view,
        );
        if hr < 0 {
            return hr;
        }
    } else {
        (*v).u.buffer.resource_view = core::ptr::null_mut();
    }

    return S_OK;
}
unsafe extern "C" fn parse_fx10_buffer(
    data: *const core::ffi::c_char,
    data_size: size_t,
    ptr: *mut *const core::ffi::c_char,
    local: BOOL,
    l: *mut d3d10_effect_variable,
) -> HRESULT {
    // effect.c's function-local `enum buffer_flags { IS_TBUFFER = 1 };`
    const IS_TBUFFER: uint32_t = 1;
    let prefix: *const core::ffi::c_char = if local != 0 {
        b"Local\0".as_ptr() as *const core::ffi::c_char
    } else {
        b"Shared\0".as_ptr() as *const core::ffi::c_char
    };
    let mut offset: uint32_t;
    let mut flags: uint32_t;
    let mut i: core::ffi::c_uint;
    let mut hr: HRESULT;
    let mut stride: core::ffi::c_uint = 0;

    (*l).type_ = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<d3d10_effect_type>() as size_t) as _,
    ) as *mut d3d10_effect_type;
    if (*l).type_.is_null() {
        ERR!("Failed to allocate local buffer type memory.\n");
        return E_OUTOFMEMORY;
    }
    (*(*l).type_).ID3D10EffectType_iface.lpVtbl =
        &raw const d3d10_effect_type_vtbl as *const ID3D10EffectTypeVtbl;
    (*(*l).type_).type_class = D3D10_SVC_OBJECT;
    (*(*l).type_).effect = (*l).effect as *mut d3d10_effect;

    offset = read_u32(ptr);
    TRACE!("%s buffer name at offset %#x.\n", prefix, offset);

    if fx10_copy_string(data, data_size, offset as DWORD, &raw mut (*l).name) == 0 {
        ERR!("Failed to copy name.\n");
        return E_OUTOFMEMORY;
    }
    TRACE!("%s buffer name: %s.\n", prefix, debugstr_a((*l).name));

    (*l).data_size = read_u32(ptr);
    TRACE!("%s buffer data size: %#x.\n", prefix, (*l).data_size);

    flags = read_u32(ptr);
    TRACE!("%s buffer flags: %#x.\n", prefix, flags);

    if (flags & IS_TBUFFER) != 0 {
        (*(*l).type_).basetype = D3D10_SVT_TBUFFER;
        copy_name(
            b"tbuffer\0".as_ptr() as *const core::ffi::c_char,
            &raw mut (*(*l).type_).name,
        );
    } else {
        (*(*l).type_).basetype = D3D10_SVT_CBUFFER;
        copy_name(
            b"cbuffer\0".as_ptr() as *const core::ffi::c_char,
            &raw mut (*(*l).type_).name,
        );
    }
    if (*(*l).type_).name.is_null() {
        ERR!("Failed to copy name.\n");
        return E_OUTOFMEMORY;
    }

    flags &= !IS_TBUFFER;
    if flags != 0 {
        ERR!("Unexpected buffer flags %#x.\n", flags);
        return E_FAIL;
    }

    (*(*l).type_).member_count = read_u32(ptr) as core::ffi::c_uint;
    TRACE!("%s buffer member count: %#x.\n", prefix, (*(*l).type_).member_count);

    (*l).explicit_bind_point = read_u32(ptr) as core::ffi::c_uint;
    TRACE!("%s buffer explicit bind point: %#x.\n", prefix, (*l).explicit_bind_point);

    if ((*(*l).effect).flags & D3D10_EFFECT_IS_POOL) != 0 {
        (*l).flag |= D3D10_EFFECT_VARIABLE_POOLED;
    }

    if local != 0 {
        (*l).annotations.count = read_u32(ptr) as core::ffi::c_uint;
        TRACE!("Local buffer has %u annotations.\n", (*l).annotations.count);

        hr = parse_fx10_annotations(data, data_size, ptr, (*l).effect, &raw mut (*l).annotations);
        if hr < 0 {
            ERR!("Failed to parse buffer annotations, hr %#lx.\n", hr);
            return hr;
        }
    }

    (*l).members = calloc(
        ((*(*l).type_).member_count as size_t) as _,
        (core::mem::size_of::<d3d10_effect_variable>() as size_t) as _,
    ) as *mut d3d10_effect_variable;
    if (*l).members.is_null() {
        ERR!("Failed to allocate members memory.\n");
        return E_OUTOFMEMORY;
    }

    (*(*l).type_).members = calloc(
        ((*(*l).type_).member_count as size_t) as _,
        (core::mem::size_of::<d3d10_effect_type_member>() as size_t) as _,
    ) as *mut d3d10_effect_type_member;
    if (*(*l).type_).members.is_null() {
        ERR!("Failed to allocate type members memory.\n");
        return E_OUTOFMEMORY;
    }

    if local != 0 {
        (*l).u.buffer.local_buffer = calloc(
            (1 as size_t) as _,
            ((*l).data_size as size_t) as _,
        ) as *mut BYTE;
        if (*l).u.buffer.local_buffer.is_null() {
            ERR!("Failed to allocate local constant buffer memory.\n");
            return E_OUTOFMEMORY;
        }
    }

    i = 0;
    while i < (*(*l).type_).member_count {
        let v: *mut d3d10_effect_variable = (*l).members.offset(i as isize);
        let typem: *mut d3d10_effect_type_member = (*(*l).type_).members.offset(i as isize);

        (*v).buffer = l;
        (*v).effect = (*l).effect;

        hr = parse_fx10_numeric_variable(data, data_size, ptr, local, v);
        if hr < 0 {
            return hr;
        }

        (*typem).type_ = (*v).type_;

        if copy_name((*v).name, &raw mut (*typem).name) == 0 {
            ERR!("Failed to copy name.\n");
            return E_OUTOFMEMORY;
        }
        TRACE!("Variable name: %s.\n", debugstr_a((*typem).name));

        if copy_name((*v).semantic, &raw mut (*typem).semantic) == 0 {
            ERR!("Failed to copy name.\n");
            return E_OUTOFMEMORY;
        }
        TRACE!("Variable semantic: %s.\n", debugstr_a((*typem).semantic));

        (*typem).buffer_offset = (*v).buffer_offset;
        TRACE!("Variable buffer offset: %u.\n", (*typem).buffer_offset);

        (*(*l).type_).size_packed = (*(*l).type_)
            .size_packed
            .wrapping_add((*(*v).type_).size_packed);

        if ((*v).flag & D3D10_EFFECT_VARIABLE_EXPLICIT_BIND_POINT) != 0 {
            if ((*(*v).type_).size_unpacked as uint32_t).wrapping_add((*v).buffer_offset)
                > stride as uint32_t
            {
                stride = ((*(*v).type_).size_unpacked as uint32_t).wrapping_add((*v).buffer_offset)
                    as core::ffi::c_uint;
            }
        } else {
            if (*(*v).type_).type_class as core::ffi::c_uint
                == D3D10_SVC_STRUCT as core::ffi::c_uint
            {
                stride = (stride + 0xf) & !0xf;
            }

            if ((stride & 0xf) + (*(*v).type_).size_unpacked as core::ffi::c_uint)
                > 0x10
            {
                stride = (stride + 0xf) & !0xf;
            }

            stride = stride.wrapping_add((*(*v).type_).size_unpacked as core::ffi::c_uint);
        }
        i = i.wrapping_add(1);
    }

    (*(*l).type_).size_unpacked =
        (stride + 0xf) & !0xf;
    (*(*l).type_).stride = (*(*l).type_).size_unpacked;

    TRACE!("%s constant buffer:\n", prefix);
    TRACE!("\tType name: %s.\n", debugstr_a((*(*l).type_).name));
    TRACE!("\tElement count: %u.\n", (*(*l).type_).element_count);
    TRACE!("\tMember count: %u.\n", (*(*l).type_).member_count);
    TRACE!("\tUnpacked size: %#x.\n", (*(*l).type_).size_unpacked);
    TRACE!("\tStride: %#x.\n", (*(*l).type_).stride);
    TRACE!("\tPacked size %#x.\n", (*(*l).type_).size_packed);
    TRACE!("\tBasetype: %s.\n", debug_d3d10_shader_variable_type((*(*l).type_).basetype));
    TRACE!("\tTypeclass: %s.\n", debug_d3d10_shader_variable_class((*(*l).type_).type_class));

    if local != 0 && (*l).data_size != 0 {
        hr = create_buffer_object(l);
        if hr < 0 {
            WARN!("Failed to create a buffer object, hr %#lx.\n", hr);
            return hr;
        }
    }

    if (*l).explicit_bind_point != !0 {
        (*l).flag |= D3D10_EFFECT_VARIABLE_EXPLICIT_BIND_POINT;
    }

    return S_OK;
}
unsafe extern "C" fn d3d10_effect_type_member_destroy(typem: *mut d3d10_effect_type_member) {
    free((*typem).semantic as *mut core::ffi::c_void);
    free((*typem).name as *mut core::ffi::c_void);
}
unsafe extern "C" fn d3d10_effect_type_destroy(entry: *mut wine_rb_entry, context: *mut core::ffi::c_void) {
    let _ = context;
    let t: *mut d3d10_effect_type = WINE_RB_ENTRY_VALUE!(entry, d3d10_effect_type, entry);

    if !(*t).elementtype.is_null() {
        free((*(*t).elementtype).name as *mut core::ffi::c_void);
        free((*t).elementtype as *mut core::ffi::c_void);
    }

    if !(*t).members.is_null() {
        let mut i: core::ffi::c_uint = 0;
        while i < (*t).member_count {
            d3d10_effect_type_member_destroy((*t).members.add(i as usize));
            i = i.wrapping_add(1);
        }
        free((*t).members as *mut core::ffi::c_void);
    }

    free((*t).name as *mut core::ffi::c_void);
    free(t as *mut core::ffi::c_void);
}
unsafe extern "C" fn d3d10_effect_types_match(
    t1: *const d3d10_effect_type,
    t2: *const d3d10_effect_type,
) -> BOOL {
    let mut i: ::core::ffi::c_uint = 0;

    if strcmp((*t1).name, (*t2).name) != 0 {
        return (FALSE) as BOOL;
    }
    if (*t1).basetype as ::core::ffi::c_uint != (*t2).basetype as ::core::ffi::c_uint {
        return (FALSE) as BOOL;
    }
    if (*t1).type_class as ::core::ffi::c_uint != (*t2).type_class as ::core::ffi::c_uint {
        return (FALSE) as BOOL;
    }
    if (*t1).element_count != (*t2).element_count {
        return (FALSE) as BOOL;
    }
    if (*t1).element_count != 0 {
        return d3d10_effect_types_match((*t1).elementtype, (*t2).elementtype);
    }
    if (*t1).member_count != (*t2).member_count {
        return (FALSE) as BOOL;
    }
    if (*t1).column_count != (*t2).column_count {
        return (FALSE) as BOOL;
    }
    if (*t1).row_count != (*t2).row_count {
        return (FALSE) as BOOL;
    }

    i = 0;
    while i < (*t1).member_count {
        if strcmp(
            (*(*t1).members.offset(i as isize)).name,
            (*(*t2).members.offset(i as isize)).name,
        ) != 0
        {
            return (FALSE) as BOOL;
        }
        if (*(*t1).members.offset(i as isize)).buffer_offset
            != (*(*t2).members.offset(i as isize)).buffer_offset
        {
            return (FALSE) as BOOL;
        }
        if d3d10_effect_types_match(
            (*(*t1).members.offset(i as isize)).type_,
            (*(*t2).members.offset(i as isize)).type_,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
        i = i.wrapping_add(1);
    }

    return (TRUE) as BOOL;
}
unsafe extern "C" fn d3d10_effect_validate_shared_variable(
    effect: *const d3d10_effect,
    v: *const d3d10_effect_variable,
) -> HRESULT {
    let mut sv: *mut d3d10_effect_variable = core::ptr::null_mut();
    match (*(*v).type_).basetype {
        D3D10_SVT_CBUFFER | D3D10_SVT_TBUFFER => {
            sv = d3d10_effect_get_buffer_by_name((*effect).pool, (*v).name);
        }
        _ => {
            sv = d3d10_effect_get_variable_by_name((*effect).pool, (*v).name);
        }
    }

    if sv.is_null() {
        WARN!(
            b"Variable %s wasn't found in the pool.\n\0".as_ptr() as PCHAR,
            debugstr_a((*v).name),
        );
        return E_INVALIDARG;
    }

    if d3d10_effect_types_match((*sv).type_, (*v).type_) == 0 {
        WARN!(
            b"Variable %s type does not match pool type.\n\0".as_ptr() as PCHAR,
            debugstr_a((*v).name),
        );
        return E_INVALIDARG;
    }

    S_OK
}
unsafe extern "C" fn parse_fx10_body(
    e: *mut d3d10_effect,
    data: *const core::ffi::c_char,
    data_size: size_t,
) -> HRESULT {
    let mut ptr: *const core::ffi::c_char = core::ptr::null();
    let mut i: core::ffi::c_uint;
    let mut hr: HRESULT;

    if ((*e).index_offset as size_t) >= data_size {
        WARN!("Invalid index offset %#x (data size %#Ix).\n", (*e).index_offset, data_size);
        return E_FAIL;
    }
    ptr = data.offset((*e).index_offset as isize);

    (*e).local_buffers = calloc(
        ((*e).local_buffer_count as size_t) as _,
        (core::mem::size_of::<d3d10_effect_variable>() as size_t) as _,
    ) as *mut d3d10_effect_variable;
    if (*e).local_buffers.is_null() {
        ERR!("Failed to allocate local buffer memory.\n");
        return E_OUTOFMEMORY;
    }

    (*e).object_variables = calloc(
        ((*e).object_count as size_t) as _,
        (core::mem::size_of::<d3d10_effect_variable>() as size_t) as _,
    ) as *mut d3d10_effect_variable;
    if (*e).object_variables.is_null() {
        ERR!("Failed to allocate object variables memory.\n");
        return E_OUTOFMEMORY;
    }

    (*e).anonymous_shaders = calloc(
        ((*e).anonymous_shader_count as size_t) as _,
        (core::mem::size_of::<d3d10_effect_anonymous_shader>() as size_t) as _,
    ) as *mut d3d10_effect_anonymous_shader;
    if (*e).anonymous_shaders.is_null() {
        ERR!("Failed to allocate anonymous shaders memory\n");
        return E_OUTOFMEMORY;
    }

    (*e).shaders.v = calloc(
        ((*e).shaders.count as size_t) as _,
        (core::mem::size_of::<*mut d3d10_effect_variable>() as size_t) as _,
    ) as *mut *mut d3d10_effect_variable;
    if (*e).shaders.v.is_null() {
        ERR!("Failed to allocate used shaders memory\n");
        return E_OUTOFMEMORY;
    }

    (*e).samplers.v = calloc(
        ((*e).samplers.count as size_t) as _,
        (core::mem::size_of::<*mut d3d10_effect_variable>() as size_t) as _,
    ) as *mut *mut d3d10_effect_variable;
    if (*e).samplers.v.is_null() {
        ERR!("Failed to allocate samplers array.\n");
        return E_OUTOFMEMORY;
    }

    (*e).blend_states.v = calloc(
        ((*e).blend_states.count as size_t) as _,
        (core::mem::size_of::<*mut d3d10_effect_variable>() as size_t) as _,
    ) as *mut *mut d3d10_effect_variable;
    if (*e).blend_states.v.is_null() {
        ERR!("Failed to allocate blend states array.\n");
        return E_OUTOFMEMORY;
    }

    (*e).ds_states.v = calloc(
        ((*e).ds_states.count as size_t) as _,
        (core::mem::size_of::<*mut d3d10_effect_variable>() as size_t) as _,
    ) as *mut *mut d3d10_effect_variable;
    if (*e).ds_states.v.is_null() {
        ERR!("Failed to allocate depth stencil states array.\n");
        return E_OUTOFMEMORY;
    }

    (*e).rs_states.v = calloc(
        ((*e).rs_states.count as size_t) as _,
        (core::mem::size_of::<*mut d3d10_effect_variable>() as size_t) as _,
    ) as *mut *mut d3d10_effect_variable;
    if (*e).rs_states.v.is_null() {
        ERR!("Failed to allocate rasterizer states array.\n");
        return E_OUTOFMEMORY;
    }

    (*e).techniques = calloc(
        ((*e).technique_count as size_t) as _,
        (core::mem::size_of::<d3d10_effect_technique>() as size_t) as _,
    ) as *mut d3d10_effect_technique;
    if (*e).techniques.is_null() {
        ERR!("Failed to allocate techniques memory\n");
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < (*e).local_buffer_count {
        let l: *mut d3d10_effect_variable = (*e).local_buffers.offset(i as isize);
        (*l).ID3D10EffectVariable_iface.lpVtbl =
            &raw const d3d10_effect_constant_buffer_vtbl as *const ID3D10EffectVariableVtbl;
        (*l).effect = e;
        (*l).buffer = &raw mut null_local_buffer;

        hr = parse_fx10_buffer(data, data_size, &raw mut ptr, (TRUE) as BOOL, l);
        if hr < 0 {
            return hr;
        }
        i = i.wrapping_add(1);
    }

    i = 0;
    while i < (*e).object_count {
        let v: *mut d3d10_effect_variable = (*e).object_variables.offset(i as isize);
        (*v).effect = e;
        (*v).ID3D10EffectVariable_iface.lpVtbl =
            &raw const d3d10_effect_variable_vtbl as *const ID3D10EffectVariableVtbl;
        (*v).buffer = &raw mut null_local_buffer;

        hr = parse_fx10_object_variable(data, data_size, &raw mut ptr, (FALSE) as BOOL, v);
        if hr < 0 {
            return hr;
        }
        i = i.wrapping_add(1);
    }

    i = 0;
    while i < (*e).shared_buffer_count {
        let mut b: d3d10_effect_variable = core::mem::zeroed();
        b.ID3D10EffectVariable_iface.lpVtbl = core::ptr::null();
        b.effect = e;

        hr = parse_fx10_buffer(data, data_size, &raw mut ptr, (FALSE) as BOOL, &raw mut b);
        if hr < 0 {
            d3d10_effect_variable_destroy(&raw mut b);
            return hr;
        }

        hr = d3d10_effect_validate_shared_variable(e, &raw mut b);
        d3d10_effect_variable_destroy(&raw mut b);
        if hr < 0 {
            return hr;
        }
        i = i.wrapping_add(1);
    }

    i = 0;
    while i < (*e).shared_object_count {
        let mut o: d3d10_effect_variable = core::mem::zeroed();
        o.ID3D10EffectVariable_iface.lpVtbl = core::ptr::null();
        o.effect = e;

        hr = parse_fx10_object_variable(data, data_size, &raw mut ptr, (TRUE) as BOOL, &raw mut o);
        if hr < 0 {
            d3d10_effect_variable_destroy(&raw mut o);
            return hr;
        }

        hr = d3d10_effect_validate_shared_variable(e, &raw mut o);
        d3d10_effect_variable_destroy(&raw mut o);
        if hr < 0 {
            return hr;
        }
        i = i.wrapping_add(1);
    }

    i = 0;
    while i < (*e).technique_count {
        let t: *mut d3d10_effect_technique = (*e).techniques.offset(i as isize);
        (*t).ID3D10EffectTechnique_iface.lpVtbl =
            &raw const d3d10_effect_technique_vtbl as *const ID3D10EffectTechniqueVtbl;
        (*t).effect = e;

        hr = parse_fx10_technique(data, data_size, &raw mut ptr, t);
        if hr < 0 {
            return hr;
        }
        i = i.wrapping_add(1);
    }

    S_OK
}
unsafe extern "C" fn parse_fx10(
    e: *mut d3d10_effect,
    data: *const core::ffi::c_char,
    data_size: size_t,
) -> HRESULT {
    let mut ptr: *const core::ffi::c_char = data;
    let mut unused: u32 = 0;

    if require_space(0, 19, core::mem::size_of::<u32>() as size_t, data_size) == 0
    {
        WARN!("Invalid data size %#Ix.\n", data_size);
        return E_INVALIDARG;
    }

    (*e).version = read_u32(&raw mut ptr) as _;
    TRACE!("Target: %#x.\n", (*e).version);

    (*e).local_buffer_count = read_u32(&raw mut ptr) as _;
    TRACE!("Local buffer count: %u.\n", (*e).local_buffer_count);

    (*e).numeric_variable_count = read_u32(&raw mut ptr) as _;
    TRACE!("Numeric variable count: %u.\n", (*e).numeric_variable_count);

    (*e).object_count = read_u32(&raw mut ptr) as _;
    TRACE!("Object count: %u.\n", (*e).object_count);

    (*e).shared_buffer_count = read_u32(&raw mut ptr) as _;
    TRACE!("Pool buffer count: %u.\n", (*e).shared_buffer_count);

    unused = read_u32(&raw mut ptr) as _;
    TRACE!("Pool variable count: %u.\n", unused);

    (*e).shared_object_count = read_u32(&raw mut ptr) as _;
    TRACE!("Pool objects count: %u.\n", (*e).shared_object_count);

    (*e).technique_count = read_u32(&raw mut ptr) as _;
    TRACE!("Technique count: %u.\n", (*e).technique_count);

    (*e).index_offset = read_u32(&raw mut ptr) as _;
    TRACE!("Index offset: %#x.\n", (*e).index_offset);

    unused = read_u32(&raw mut ptr) as _;
    TRACE!("String count: %u.\n", unused);

    (*e).texture_count = read_u32(&raw mut ptr) as _;
    TRACE!("Texture count: %u.\n", (*e).texture_count);

    (*e).ds_states.count = read_u32(&raw mut ptr) as _;
    TRACE!("Depthstencilstate count: %u.\n", (*e).ds_states.count);

    (*e).blend_states.count = read_u32(&raw mut ptr) as _;
    TRACE!("Blendstate count: %u.\n", (*e).blend_states.count);

    (*e).rs_states.count = read_u32(&raw mut ptr) as _;
    TRACE!("Rasterizerstate count: %u.\n", (*e).rs_states.count);

    (*e).samplers.count = read_u32(&raw mut ptr) as _;
    TRACE!("Samplerstate count: %u.\n", (*e).samplers.count);

    (*e).rtvs.count = read_u32(&raw mut ptr) as _;
    TRACE!("Rendertargetview count: %u.\n", (*e).rtvs.count);

    (*e).dsvs.count = read_u32(&raw mut ptr) as _;
    TRACE!("Depthstencilview count: %u.\n", (*e).dsvs.count);

    (*e).shaders.count = read_u32(&raw mut ptr) as _;
    TRACE!("Used shader count: %u.\n", (*e).shaders.count);

    (*e).anonymous_shader_count = read_u32(&raw mut ptr) as _;
    TRACE!("Anonymous shader count: %u.\n", (*e).anonymous_shader_count);

    if (*e).pool.is_null() && ((*e).shared_object_count != 0 || (*e).shared_buffer_count != 0)
    {
        WARN!("Effect requires a pool to load.\n");
        return E_FAIL;
    }

    return parse_fx10_body(e, ptr, data_size.wrapping_sub(ptr.offset_from(data) as size_t));
}
#[no_mangle]
pub unsafe extern "C" fn d3d10_effect_parse(effect: *mut d3d10_effect, data: *const core::ffi::c_void, data_size: SIZE_T) -> HRESULT {
    let dxbc = vkd3d_shader_code {
        code: data,
        size: data_size as size_t,
    };
    let mut section: *const vkd3d_shader_dxbc_section_desc = core::ptr::null();
    let mut dxbc_desc: vkd3d_shader_dxbc_desc = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;
    let mut i: core::ffi::c_uint;
    let mut ret: core::ffi::c_int;

    ret = vkd3d_shader_parse_dxbc(&dxbc, 0, &mut dxbc_desc, core::ptr::null_mut());
    if ret < 0 {
        WARN!(b"Failed to parse DXBC, ret %d.\n\0".as_ptr() as PCHAR, ret);
        return E_FAIL;
    }

    i = 0;
    while (i as size_t) < dxbc_desc.section_count {
        section = dxbc_desc.sections.add(i as usize);

        if (*section).tag != TAG_FX10 {
            i += 1;
            continue;
        }

        hr = parse_fx10(
            effect,
            (*section).data.code as *const core::ffi::c_char,
            (*section).data.size,
        );
        if hr < 0 {
            break;
        }
        i += 1;
    }

    vkd3d_shader_free_dxbc(&mut dxbc_desc);

    hr
}
unsafe extern "C" fn d3d10_effect_shader_variable_destroy(
    s: *mut d3d10_effect_shader_variable,
    type_: D3D10_SHADER_VARIABLE_TYPE,
) {
    if !(*s).reflection.is_null() {
        (*(*(*s).reflection).lpVtbl)
            .Release
            .unwrap_unchecked()((*s).reflection);
    }
    if !(*s).input_signature.is_null() {
        ID3D10Blob_Release((*s).input_signature);
    }
    if !(*s).bytecode.is_null() {
        ID3D10Blob_Release((*s).bytecode);
    }

    match type_ as ::core::ffi::c_uint {
        D3D10_SVT_VERTEXSHADER | D3D10_SVT_PIXELSHADER | D3D10_SVT_GEOMETRYSHADER => {
            if !(*s).shader.object.is_null() {
                IUnknown_Release((*s).shader.object);
            }
        }
        _ => {
            WINE_FIXME!("Unhandled shader type %s.\n", debug_d3d10_shader_variable_type(type_));
        }
    }
    if (*s).resource_count != 0 {
        free((*s).resources as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn d3d10_effect_annotations_destroy(a: *mut d3d10_effect_annotations) {
    let mut i = 0;
    if (*a).elements.is_null() {
        return;
    }
    while i < (*a).count {
        d3d10_effect_variable_destroy((*a).elements.offset(i as isize));
        i += 1;
    }
    free((*a).elements as *mut core::ffi::c_void);
    (*a).elements = core::ptr::null_mut();
    (*a).count = 0;
}
unsafe extern "C" fn d3d10_effect_variable_destroy(v: *mut d3d10_effect_variable) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut elem_count: ::core::ffi::c_uint = 0;

    free((*v).name as *mut ::core::ffi::c_void);
    free((*v).semantic as *mut ::core::ffi::c_void);
    d3d10_effect_annotations_destroy(&raw mut (*v).annotations);

    if !(*v).members.is_null() {
        i = 0;
        while i < (*(*v).type_).member_count {
            d3d10_effect_variable_destroy((*v).members.offset(i as isize) as *mut d3d10_effect_variable);
            i = i.wrapping_add(1);
        }
        free((*v).members as *mut ::core::ffi::c_void);
    }

    if !(*v).elements.is_null() {
        i = 0;
        while i < (*(*v).type_).element_count {
            d3d10_effect_variable_destroy((*v).elements.offset(i as isize) as *mut d3d10_effect_variable);
            i = i.wrapping_add(1);
        }
        free((*v).elements as *mut ::core::ffi::c_void);
    }

    if !(*v).type_.is_null() {
        match (*(*v).type_).basetype as ::core::ffi::c_uint {
            D3D10_SVT_VERTEXSHADER | D3D10_SVT_PIXELSHADER | D3D10_SVT_GEOMETRYSHADER => {
                d3d10_effect_shader_variable_destroy(&raw mut (*v).u.shader, (*(*v).type_).basetype);
            }
            D3D10_SVT_DEPTHSTENCIL | D3D10_SVT_BLEND | D3D10_SVT_RASTERIZER | D3D10_SVT_SAMPLER => {
                if !(*v).u.state.object.object.is_null() {
                    IUnknown_Release((*v).u.state.object.object);
                }
                d3d10_effect_clear_prop_dependencies(&raw mut (*v).u.state.dependencies);
            }
            D3D10_SVT_TEXTURE1D | D3D10_SVT_TEXTURE1DARRAY | D3D10_SVT_TEXTURE2D | D3D10_SVT_TEXTURE2DARRAY | D3D10_SVT_TEXTURE2DMS | D3D10_SVT_TEXTURE2DMSARRAY | D3D10_SVT_TEXTURE3D | D3D10_SVT_TEXTURECUBE => {
                if !((*v).u.resource.parent == 0) {
                    if (*(*v).type_).element_count == 0 {
                        elem_count = 1;
                    } else {
                        elem_count = (*(*v).type_).element_count;
                    }
                    i = 0;
                    while i < elem_count {
                        if !(*(*v).u.resource.srv.offset(i as isize)).is_null() {
                            ID3D10ShaderResourceView_Release(*(*v).u.resource.srv.offset(i as isize));
                        }
                        i = i.wrapping_add(1);
                    }
                    free((*v).u.resource.srv as *mut ::core::ffi::c_void);
                }
            }
            D3D10_SVT_STRING => {
                free((*v).u.buffer.local_buffer as *mut ::core::ffi::c_void);
            }
            _ => {}
        }
    }
}
unsafe extern "C" fn d3d10_effect_pass_destroy(p: *mut d3d10_effect_pass) {
    free((*p).name as *mut core::ffi::c_void);
    d3d10_effect_annotations_destroy(core::ptr::addr_of_mut!((*p).annotations));
    d3d10_effect_clear_prop_dependencies(core::ptr::addr_of_mut!((*p).dependencies));
}
unsafe extern "C" fn d3d10_effect_technique_destroy(t: *mut d3d10_effect_technique) {
    let mut i: core::ffi::c_uint = 0;

    free((*t).name as *mut core::ffi::c_void);
    if !(*t).passes.is_null() {
        i = 0;
        while i < (*t).pass_count {
            d3d10_effect_pass_destroy((*t).passes.add(i as usize));
            i = i.wrapping_add(1);
        }
        free((*t).passes as *mut core::ffi::c_void);
    }

    d3d10_effect_annotations_destroy(core::ptr::addr_of_mut!((*t).annotations));
}
unsafe extern "C" fn d3d10_effect_local_buffer_destroy(l: *mut d3d10_effect_variable) {
    let mut i: core::ffi::c_uint;

    free((*l).name as *mut core::ffi::c_void);
    if !(*l).members.is_null() {
        i = 0;
        while i < (*(*l).type_).member_count {
            d3d10_effect_variable_destroy((*l).members.offset(i as isize) as *mut d3d10_effect_variable);
            i = i.wrapping_add(1);
        }
        free((*l).members as *mut core::ffi::c_void);
    }

    if !(*l).type_.is_null() {
        d3d10_effect_type_destroy(&raw mut (*(*l).type_).entry, core::ptr::null_mut());
    }

    d3d10_effect_annotations_destroy(&raw mut (*l).annotations);
    free((*l).u.buffer.local_buffer as *mut core::ffi::c_void);

    if !(*l).u.buffer.buffer.is_null() {
        ID3D10Buffer_Release((*l).u.buffer.buffer);
    }
    if !(*l).u.buffer.resource_view.is_null() {
        ID3D10ShaderResourceView_Release((*l).u.buffer.resource_view);
    }
}
unsafe extern "C" fn impl_from_ID3D10Effect(iface: *mut ID3D10Effect) -> *mut d3d10_effect {
    CONTAINING_RECORD!(iface, d3d10_effect, ID3D10Effect_iface)
}

unsafe extern "system" fn d3d10_effect_QueryInterface(iface: *mut ID3D10Effect, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_ID3D10Effect) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        IUnknown_AddRef((iface).cast());
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d10_effect_AddRef(iface: *mut ID3D10Effect) -> ULONG {
    let This: *mut d3d10_effect = impl_from_ID3D10Effect(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).refcount) as *mut core::ffi::c_long) as ULONG;

    refcount
}

unsafe extern "system" fn d3d10_effect_Release(iface: *mut ID3D10Effect) -> ULONG {
    let effect: *mut d3d10_effect = impl_from_ID3D10Effect(iface);
    let mut refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*effect).refcount) as *mut core::ffi::c_long) as ULONG;

    if refcount == 0 {
        let mut i: core::ffi::c_uint = 0;

        if !(*effect).techniques.is_null() {
            i = 0;
            while i < (*effect).technique_count {
                d3d10_effect_technique_destroy((*effect).techniques.add(i as usize));
                i = i.wrapping_add(1);
            }
            free((*effect).techniques as *mut core::ffi::c_void);
        }

        if !(*effect).object_variables.is_null() {
            i = 0;
            while i < (*effect).object_count {
                d3d10_effect_variable_destroy((*effect).object_variables.add(i as usize));
                i = i.wrapping_add(1);
            }
            free((*effect).object_variables as *mut core::ffi::c_void);
        }

        if !(*effect).local_buffers.is_null() {
            i = 0;
            while i < (*effect).local_buffer_count {
                d3d10_effect_local_buffer_destroy((*effect).local_buffers.add(i as usize) as *mut d3d10_effect_variable);
                i = i.wrapping_add(1);
            }
            free((*effect).local_buffers as *mut core::ffi::c_void);
        }

        if !(*effect).anonymous_shaders.is_null() {
            i = 0;
            while i < (*effect).anonymous_shader_count {
                d3d10_effect_variable_destroy(core::ptr::addr_of_mut!((*(*effect).anonymous_shaders.add(i as usize)).shader));
                free((*(*effect).anonymous_shaders.add(i as usize)).type_.name as *mut core::ffi::c_void);
                i = i.wrapping_add(1);
            }
            free((*effect).anonymous_shaders as *mut core::ffi::c_void);
        }

        free((*effect).shaders.v as *mut core::ffi::c_void);
        free((*effect).samplers.v as *mut core::ffi::c_void);
        free((*effect).rtvs.v as *mut core::ffi::c_void);
        free((*effect).dsvs.v as *mut core::ffi::c_void);
        free((*effect).blend_states.v as *mut core::ffi::c_void);
        free((*effect).ds_states.v as *mut core::ffi::c_void);
        free((*effect).rs_states.v as *mut core::ffi::c_void);

        wine_rb_destroy(
            core::ptr::addr_of_mut!((*effect).types),
            Some(d3d10_effect_type_destroy as unsafe extern "C" fn(*mut rb_entry, *mut core::ffi::c_void) -> ()),
            core::ptr::null_mut(),
        );

        if !(*effect).pool.is_null() {
            IUnknown_Release(core::ptr::addr_of_mut!((*(*effect).pool).ID3D10Effect_iface) as *mut _);
        }
        ID3D10Device_Release((*effect).device);
        free(effect as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d3d10_effect_IsValid(iface: *mut ID3D10Effect) -> BOOL {
    // FIXME("iface %p stub!\n", iface);
    (FALSE as i32)
}
unsafe extern "system" fn d3d10_effect_IsPool(iface: *mut ID3D10Effect) -> BOOL {
    let effect: *mut d3d10_effect = impl_from_ID3D10Effect(iface);

    return ((*effect).ID3D10Effect_iface.lpVtbl == &raw const d3d10_effect_pool_effect_vtbl) as BOOL;
}

unsafe extern "system" fn d3d10_effect_GetDevice(iface: *mut ID3D10Effect, device: *mut *mut ID3D10Device) -> HRESULT {
    let This: *mut d3d10_effect = impl_from_ID3D10Effect(iface);
    ID3D10Device_AddRef((*This).device);
    *device = (*This).device;
    return S_OK;
}
unsafe extern "C" fn d3d10_effect_get_desc(effect: *const d3d10_effect, desc: *mut D3D10_EFFECT_DESC) {
    (*desc).IsChildEffect = (!(*effect).pool.is_null()) as BOOL;
    (*desc).ConstantBuffers = (*effect).local_buffer_count as UINT;
    (*desc).SharedConstantBuffers = 0 as UINT;
    (*desc).GlobalVariables = (*effect)
        .object_count
        .wrapping_add((*effect).numeric_variable_count) as UINT;
    (*desc).SharedGlobalVariables = 0 as UINT;
    (*desc).Techniques = (*effect).technique_count as UINT;
}

unsafe extern "system" fn d3d10_effect_GetDesc(iface: *mut ID3D10Effect, desc: *mut D3D10_EFFECT_DESC) -> HRESULT {
    let effect: *mut d3d10_effect = impl_from_ID3D10Effect(iface);
    let mut pool_desc: D3D10_EFFECT_DESC = core::mem::zeroed();
    if desc.is_null() {
        return E_INVALIDARG;
    }
    if !(*effect).pool.is_null() {
        d3d10_effect_get_desc((*effect).pool, &raw mut pool_desc);
    }
    d3d10_effect_get_desc(effect, desc);
    (*desc).SharedConstantBuffers = pool_desc.ConstantBuffers;
    (*desc).SharedGlobalVariables = pool_desc.GlobalVariables;
    return S_OK;
}
unsafe extern "C" fn d3d10_effect_get_buffer_by_index(
    effect: *mut d3d10_effect,
    mut index: u32,
) -> *mut d3d10_effect_variable {
    if index < (*effect).local_buffer_count {
        return (*effect).local_buffers.add(index as usize);
    }
    index -= (*effect).local_buffer_count;

    if !(*effect).pool.is_null() {
        d3d10_effect_get_buffer_by_index((*effect).pool, index)
    } else {
        core::ptr::null_mut()
    }
}
unsafe extern "C" fn is_var_shared(v: *const d3d10_effect_variable) -> BOOL {
    (((*v).flag & D3D10_EFFECT_VARIABLE_POOLED) != 0) as BOOL
}
unsafe extern "system" fn d3d10_effect_GetConstantBufferByIndex(
    iface: *mut ID3D10Effect,
    index: UINT,
) -> *mut ID3D10EffectConstantBuffer {
    let effect: *mut d3d10_effect = impl_from_ID3D10Effect(iface);
    let mut v: *mut d3d10_effect_variable = core::ptr::null_mut();

    v = d3d10_effect_get_buffer_by_index(effect, index);
    if !v.is_null() {
        return &raw mut (*v).ID3D10EffectVariable_iface as *mut ID3D10EffectConstantBuffer;
    }

    WARN!(b"Invalid index specified\n\0".as_ptr() as PCHAR);

    return &raw mut null_local_buffer.ID3D10EffectVariable_iface as *mut ID3D10EffectConstantBuffer;
}
unsafe extern "system" fn d3d10_effect_GetConstantBufferByName(
    iface: *mut ID3D10Effect,
    name: *const ::core::ffi::c_char,
) -> *mut ID3D10EffectConstantBuffer {
    let effect: *mut d3d10_effect = impl_from_ID3D10Effect(iface);
    let mut v: *mut d3d10_effect_variable = core::ptr::null_mut::<d3d10_effect_variable>();
    WINE_TRACE!("iface %p, name %s.\n", iface, debugstr_a(name));
    v = d3d10_effect_get_buffer_by_name(effect, name);
    if !v.is_null() {
        WINE_TRACE!("Returning %sbuffer %p.\n", if is_var_shared(v) != 0 { b"shared \0" as *const u8 as *const ::core::ffi::c_char } else { b"\0" as *const u8 as *const ::core::ffi::c_char }, v);
        return &raw mut (*v).ID3D10EffectVariable_iface as *mut ID3D10EffectConstantBuffer;
    }
    WINE_WARN!("Invalid name specified\n");
    return &raw mut null_local_buffer.ID3D10EffectVariable_iface
        as *mut ID3D10EffectConstantBuffer;
}
unsafe extern "C" fn d3d10_effect_get_variable_by_index(
    effect: *const d3d10_effect,
    mut index: ::core::ffi::c_uint,
) -> *mut d3d10_effect_variable {
    let mut i: ::core::ffi::c_uint = 0;

    while i < (*effect).local_buffer_count {
        let v: *mut d3d10_effect_variable = (*effect).local_buffers.add(i as usize);
        if index < (*(*v).type_).member_count {
            return (*v).members.add(index as usize);
        }
        index = index.wrapping_sub((*(*v).type_).member_count);
        i = i.wrapping_add(1);
    }

    if index < (*effect).object_count {
        return (*effect).object_variables.add(index as usize);
    }
    index = index.wrapping_sub((*effect).object_count);

    if !(*effect).pool.is_null() {
        d3d10_effect_get_variable_by_index((*effect).pool, index)
    } else {
        ::core::ptr::null_mut()
    }
}
unsafe extern "system" fn d3d10_effect_GetVariableByIndex(iface: *mut ID3D10Effect, index: UINT) -> *mut ID3D10EffectVariable {
    let mut effect: *mut d3d10_effect = impl_from_ID3D10Effect(iface);
    let mut v: *mut d3d10_effect_variable;

    v = d3d10_effect_get_variable_by_index(effect, index);
    if !v.is_null() {
        return core::ptr::addr_of_mut!((*v).ID3D10EffectVariable_iface);
    }

    WARN!(b"Invalid index specified\n\0".as_ptr() as PCHAR);

    return core::ptr::addr_of_mut!(null_variable.ID3D10EffectVariable_iface);
}
unsafe extern "system" fn d3d10_effect_GetVariableByName(iface: *mut ID3D10Effect, name: *const core::ffi::c_char) -> *mut ID3D10EffectVariable {
    let effect: *mut d3d10_effect = impl_from_ID3D10Effect(iface);
    let mut v: *mut d3d10_effect_variable;

    if name.is_null() {
        WARN!(b"Invalid name specified\n\0".as_ptr() as PCHAR);
        return core::ptr::addr_of_mut!(null_variable.ID3D10EffectVariable_iface);
    }

    v = d3d10_effect_get_variable_by_name(effect, name);
    if !v.is_null() {
        return core::ptr::addr_of_mut!((*v).ID3D10EffectVariable_iface);
    }

    WARN!(b"Invalid name specified\n\0".as_ptr() as PCHAR);

    core::ptr::addr_of_mut!(null_variable.ID3D10EffectVariable_iface)
}
unsafe extern "C" fn d3d10_effect_get_variable_by_semantic(
    effect: *const d3d10_effect,
    semantic: *const ::core::ffi::c_char,
) -> *mut d3d10_effect_variable {
    let mut i: ::core::ffi::c_uint = 0;
    while i < (*effect).local_buffer_count {
        let l: *mut d3d10_effect_variable = (*effect).local_buffers.add(i as usize);
        let mut j: ::core::ffi::c_uint = 0;
        while j < (*(*l).type_).member_count {
            let v: *mut d3d10_effect_variable = (*l).members.add(j as usize);
            if !(*v).semantic.is_null() && stricmp((*v).semantic, semantic) == 0 {
                return v;
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = 0;
    while i < (*effect).object_count {
        let v: *mut d3d10_effect_variable = (*effect).object_variables.add(i as usize);
        if !(*v).semantic.is_null() && stricmp((*v).semantic, semantic) == 0 {
            return v;
        }
        i = i.wrapping_add(1);
    }
    if !(*effect).pool.is_null() {
        d3d10_effect_get_variable_by_semantic((*effect).pool, semantic)
    } else {
        core::ptr::null_mut::<d3d10_effect_variable>()
    }
}
unsafe extern "system" fn d3d10_effect_GetVariableBySemantic(
    iface: *mut ID3D10Effect,
    semantic: *const ::core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    let effect: *mut d3d10_effect = impl_from_ID3D10Effect(iface);
    let mut v: *mut d3d10_effect_variable;

    if semantic.is_null() {
        WARN!(b"Invalid semantic specified\n\0".as_ptr() as PCHAR);
        return &raw mut null_variable.ID3D10EffectVariable_iface;
    }

    v = d3d10_effect_get_variable_by_semantic(effect, semantic);
    if !v.is_null() {
        return &raw mut (*v).ID3D10EffectVariable_iface;
    }

    WARN!(b"Invalid semantic specified\n\0".as_ptr() as PCHAR);

    return &raw mut null_variable.ID3D10EffectVariable_iface;
}
unsafe extern "system" fn d3d10_effect_GetTechniqueByIndex(iface: *mut ID3D10Effect, index: UINT) -> *mut ID3D10EffectTechnique {
    let This: *mut d3d10_effect = impl_from_ID3D10Effect(iface);
    let t: *mut d3d10_effect_technique;
    if index >= (*This).technique_count {
        WARN!(b"Invalid index specified\n\0".as_ptr() as PCHAR);
        return core::ptr::addr_of_mut!(null_technique.ID3D10EffectTechnique_iface);
    }
    t = (*This).techniques.offset(index as isize);
    return core::ptr::addr_of_mut!((*t).ID3D10EffectTechnique_iface);
}
unsafe extern "system" fn d3d10_effect_GetTechniqueByName(iface: *mut ID3D10Effect, name: *const ::core::ffi::c_char) -> *mut ID3D10EffectTechnique {
    let This: *mut d3d10_effect = impl_from_ID3D10Effect(iface);
    let mut i: ::core::ffi::c_uint;

    if name.is_null() {
        WARN!(b"Invalid name specified\n\0".as_ptr() as *const ::core::ffi::c_char);
        return &raw mut null_technique.ID3D10EffectTechnique_iface;
    }

    i = 0;
    while i < (*This).technique_count {
        let t: *mut d3d10_effect_technique = (*This).techniques.offset(i as isize) as *mut d3d10_effect_technique;
        if !(*t).name.is_null() && strcmp((*t).name, name) == 0 {
            return &raw mut (*t).ID3D10EffectTechnique_iface;
        }
        i = i.wrapping_add(1);
    }

    WARN!(b"Invalid name specified\n\0".as_ptr() as *const ::core::ffi::c_char);

    return &raw mut null_technique.ID3D10EffectTechnique_iface;
}

unsafe extern "system" fn d3d10_effect_Optimize(iface: *mut ID3D10Effect) -> HRESULT {
    let effect: *mut d3d10_effect = impl_from_ID3D10Effect(iface);
    let mut v: *mut d3d10_effect_variable;
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;

    if ((*effect).flags & D3D10_EFFECT_OPTIMIZED) != 0 {
        return S_OK;
    }

    i = 0;
    while i < (*effect).shaders.count {
        v = *(*effect).shaders.v.offset(i as isize);

        if !(*v).u.shader.reflection.is_null() {
            ((*(*(*v).u.shader.reflection).lpVtbl).Release.unwrap_unchecked())(
                (*v).u.shader.reflection,
            );
            (*v).u.shader.reflection = core::ptr::null_mut();
        }
        if !(*v).u.shader.bytecode.is_null() {
            ID3D10Blob_Release((*v).u.shader.bytecode);
            (*v).u.shader.bytecode = core::ptr::null_mut();
        }
        free((*v).u.shader.stream_output_declaration as *mut ::core::ffi::c_void);
        (*v).u.shader.stream_output_declaration = core::ptr::null_mut();
        i = i.wrapping_add(1);
    }

    i = 0;
    while i < (*effect).technique_count {
        j = 0;
        while j < (*(*effect).techniques.offset(i as isize)).pass_count {
            free(
                (*(*(*effect).techniques.offset(i as isize)).passes.offset(j as isize)).name
                    as *mut ::core::ffi::c_void,
            );
            (*(*(*effect).techniques.offset(i as isize)).passes.offset(j as isize)).name =
                core::ptr::null_mut();
            j = j.wrapping_add(1);
        }

        free((*(*effect).techniques.offset(i as isize)).name as *mut ::core::ffi::c_void);
        (*(*effect).techniques.offset(i as isize)).name = core::ptr::null_mut();
        i = i.wrapping_add(1);
    }

    (*effect).flags |= D3D10_EFFECT_OPTIMIZED;

    S_OK
}

unsafe extern "system" fn d3d10_effect_IsOptimized(iface: *mut ID3D10Effect) -> BOOL {
    let effect: *mut d3d10_effect = impl_from_ID3D10Effect(iface);

    return (((*effect).flags & D3D10_EFFECT_OPTIMIZED) != 0) as BOOL;
}
unsafe extern "C" fn impl_from_ID3D10EffectTechnique(iface: *mut ID3D10EffectTechnique) -> *mut d3d10_effect_technique {
    (iface as usize).wrapping_sub(core::mem::offset_of!(d3d10_effect_technique, ID3D10EffectTechnique_iface) as usize) as *mut d3d10_effect_technique
}
unsafe extern "system" fn d3d10_effect_technique_IsValid(iface: *mut ID3D10EffectTechnique) -> BOOL {
    let This: *mut d3d10_effect_technique = impl_from_ID3D10EffectTechnique(iface);

    (This != core::ptr::addr_of_mut!(null_technique)) as BOOL
}

unsafe extern "system" fn d3d10_effect_technique_GetDesc(iface: *mut ID3D10EffectTechnique, desc: *mut D3D10_TECHNIQUE_DESC) -> HRESULT {
    let tech: *mut d3d10_effect_technique = impl_from_ID3D10EffectTechnique(iface);

    if tech == core::ptr::addr_of_mut!(null_technique) {
        WARN!("Null technique specified\n");
        return E_FAIL;
    }

    if desc.is_null() {
        WARN!("Invalid argument specified\n");
        return E_INVALIDARG;
    }

    (*desc).Name = (*tech).name;
    (*desc).Passes = (*tech).pass_count as UINT;
    (*desc).Annotations = (*tech).annotations.count as UINT;

    return S_OK;
}
unsafe extern "C" fn d3d10_annotation_get_by_index(
    annotations: *const d3d10_effect_annotations,
    index: ::core::ffi::c_uint,
) -> *mut ID3D10EffectVariable {
    let mut a: *mut d3d10_effect_variable = core::ptr::null_mut::<d3d10_effect_variable>();
    if index >= (*annotations).count {
        WINE_WARN!("Invalid index specified\n");
        return core::ptr::addr_of_mut!(null_variable.ID3D10EffectVariable_iface);
    }
    a = (*annotations).elements.add(index as usize) as *mut d3d10_effect_variable;
    WINE_TRACE!("Returning annotation %p, name %s.\n", a, debugstr_a((*a).name));
    core::ptr::addr_of_mut!((*a).ID3D10EffectVariable_iface)
}
unsafe extern "C" fn d3d10_annotation_get_by_name(annotations: *const d3d10_effect_annotations, name: *const core::ffi::c_char) -> *mut ID3D10EffectVariable {
    let mut i: core::ffi::c_uint = 0;
    while i < (*annotations).count {
        let a: *mut d3d10_effect_variable = (*annotations).elements.add(i as usize);
        if !(*a).name.is_null() && strcmp((*a).name, name) == 0 {
            return core::ptr::addr_of_mut!((*a).ID3D10EffectVariable_iface);
        }
        i = i.wrapping_add(1);
    }
    WARN!(b"Invalid name specified.\n\0" as *const u8 as *const core::ffi::c_char);
    core::ptr::addr_of_mut!(null_variable.ID3D10EffectVariable_iface)
}
unsafe extern "system" fn d3d10_effect_technique_GetAnnotationByIndex(
    iface: *mut ID3D10EffectTechnique,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    let tech: *mut d3d10_effect_technique = impl_from_ID3D10EffectTechnique(iface);

    return d3d10_annotation_get_by_index(core::ptr::addr_of_mut!((*tech).annotations), index);
}
unsafe extern "system" fn d3d10_effect_technique_GetAnnotationByName(iface: *mut ID3D10EffectTechnique, name: *const core::ffi::c_char) -> *mut ID3D10EffectVariable {
    let tech: *mut d3d10_effect_technique = impl_from_ID3D10EffectTechnique(iface);

    return d3d10_annotation_get_by_name(core::ptr::addr_of_mut!((*tech).annotations), name);
}
unsafe extern "system" fn d3d10_effect_technique_GetPassByIndex(iface: *mut ID3D10EffectTechnique, index: UINT) -> *mut ID3D10EffectPass {
    let This: *mut d3d10_effect_technique = impl_from_ID3D10EffectTechnique(iface);
    let mut p: *mut d3d10_effect_pass;

    if index >= (*This).pass_count {
        WARN!(b"Invalid index specified\n\0".as_ptr() as PCHAR);
        return &raw mut null_pass.ID3D10EffectPass_iface;
    }

    p = (*This).passes.add(index as usize);

    return &raw mut (*p).ID3D10EffectPass_iface;
}
unsafe extern "system" fn d3d10_effect_technique_GetPassByName(iface: *mut ID3D10EffectTechnique, name: *const core::ffi::c_char) -> *mut ID3D10EffectPass {
    let This: *mut d3d10_effect_technique = impl_from_ID3D10EffectTechnique(iface);
    let mut i: core::ffi::c_uint = 0;
    while i < (*This).pass_count {
        let p: *mut d3d10_effect_pass = (*This).passes.offset(i as isize);
        if !(*p).name.is_null() && strcmp((*p).name, name) == 0 {
            return core::ptr::addr_of_mut!((*p).ID3D10EffectPass_iface);
        }
        i = i.wrapping_add(1);
    }
    WARN!(b"Invalid name specified\n\0".as_ptr() as PCHAR);
    core::ptr::addr_of_mut!(null_pass.ID3D10EffectPass_iface)
}
unsafe extern "system" fn d3d10_effect_technique_ComputeStateBlockMask(
    iface: *mut ID3D10EffectTechnique,
    mask: *mut D3D10_STATE_BLOCK_MASK,
) -> HRESULT {
    // FIXME("iface %p,mask %p stub!\n", iface, mask);
    E_NOTIMPL
}
unsafe extern "C" fn impl_from_ID3D10EffectPass(iface: *mut ID3D10EffectPass) -> *mut d3d10_effect_pass {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d10_effect_pass, ID3D10EffectPass_iface))
        as *mut d3d10_effect_pass
}

unsafe extern "system" fn d3d10_effect_pass_IsValid(iface: *mut ID3D10EffectPass) -> BOOL {
    let This: *mut d3d10_effect_pass = impl_from_ID3D10EffectPass(iface);

    return (This != core::ptr::addr_of_mut!(null_pass)) as BOOL;
}

unsafe extern "system" fn d3d10_effect_pass_GetDesc(
    mut iface: *mut ID3D10EffectPass,
    mut desc: *mut D3D10_PASS_DESC,
) -> HRESULT {
    let mut pass: *mut d3d10_effect_pass = impl_from_ID3D10EffectPass(iface);
    let mut vs: *mut d3d10_effect_variable = core::ptr::null_mut::<d3d10_effect_variable>();
    let mut input_signature: *mut ID3D10Blob = core::ptr::null_mut::<ID3D10Blob>();
    WINE_TRACE!("iface %p, desc %p.\n", iface, desc);
    if pass == &raw mut null_pass {
        WINE_WARN!("Null pass specified\n");
        return E_FAIL;
    }
    if desc.is_null() {
        WINE_WARN!("Invalid argument specified\n");
        return E_INVALIDARG;
    }
    d3d10_effect_update_dependent_props(
        &raw mut (*pass).dependencies,
        pass as *mut core::ffi::c_void,
    );
    vs = d3d10_array_get_element((*pass).vs.shader, (*pass).vs.index);
    input_signature = (*vs).u.shader.input_signature;
    (*desc).Name = (*pass).name;
    (*desc).Annotations = (*pass).annotations.count as UINT;
    if !input_signature.is_null() {
        (*desc).pIAInputSignature = ID3D10Blob_GetBufferPointer(input_signature) as *mut BYTE;
        (*desc).IAInputSignatureSize = ID3D10Blob_GetBufferSize(input_signature);
    } else {
        (*desc).pIAInputSignature = core::ptr::null_mut::<BYTE>();
        (*desc).IAInputSignatureSize = 0 as SIZE_T;
    }
    (*desc).StencilRef = (*pass).stencil_ref;
    (*desc).SampleMask = (*pass).sample_mask;
    memcpy(
        &raw mut (*desc).BlendFactor as *mut FLOAT as *mut core::ffi::c_void,
        &raw mut (*pass).blend_factor as *mut core::ffi::c_float as *const core::ffi::c_void,
        (4 as usize).wrapping_mul(core::mem::size_of::<core::ffi::c_float>())
            as usize,
    );
    return S_OK;
}

unsafe extern "system" fn d3d10_effect_pass_GetVertexShaderDesc(
    mut iface: *mut ID3D10EffectPass,
    mut desc: *mut D3D10_PASS_SHADER_DESC,
) -> HRESULT {
    let mut pass: *mut d3d10_effect_pass = impl_from_ID3D10EffectPass(iface);

    if pass == core::ptr::addr_of_mut!(null_pass) {
        WARN!(b"Null pass specified.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    if desc.is_null() {
        WARN!(b"Invalid argument specified.\n\0".as_ptr() as PCHAR);
        return E_INVALIDARG;
    }

    d3d10_effect_update_dependent_props(core::ptr::addr_of_mut!((*pass).dependencies), pass as *mut ::core::ffi::c_void);

    (*desc).pShaderVariable =
        core::ptr::addr_of_mut!((*(*pass).vs.shader).ID3D10EffectVariable_iface) as *mut ID3D10EffectShaderVariable;
    (*desc).ShaderIndex = (*pass).vs.index as UINT;

    S_OK
}
unsafe extern "system" fn d3d10_effect_pass_GetGeometryShaderDesc(iface: *mut ID3D10EffectPass, desc: *mut D3D10_PASS_SHADER_DESC) -> HRESULT {
    let mut pass: *mut d3d10_effect_pass = impl_from_ID3D10EffectPass(iface);

    if pass == core::ptr::addr_of_mut!(null_pass) {
        WARN!("Null pass specified.\n");
        return E_FAIL;
    }

    if desc.is_null() {
        WARN!("Invalid argument specified.\n");
        return E_INVALIDARG;
    }

    d3d10_effect_update_dependent_props(core::ptr::addr_of_mut!((*pass).dependencies), pass as *mut ::core::ffi::c_void);

    (*desc).pShaderVariable = core::ptr::addr_of_mut!((*(*pass).gs.shader).ID3D10EffectVariable_iface) as *mut ID3D10EffectShaderVariable;
    (*desc).ShaderIndex = (*pass).gs.index as UINT;

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_pass_GetPixelShaderDesc(
    mut iface: *mut ID3D10EffectPass,
    mut desc: *mut D3D10_PASS_SHADER_DESC,
) -> HRESULT {
    let mut pass: *mut d3d10_effect_pass = impl_from_ID3D10EffectPass(iface);
    if pass == &raw mut null_pass {
        WARN!(b"Null pass specified.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }
    if desc.is_null() {
        WARN!(b"Invalid argument specified.\n\0".as_ptr() as PCHAR);
        return E_INVALIDARG;
    }
    d3d10_effect_update_dependent_props(&raw mut (*pass).dependencies, pass as *mut ::core::ffi::c_void);
    (*desc).pShaderVariable =
        &raw mut (*(*pass).ps.shader).ID3D10EffectVariable_iface as *mut ID3D10EffectShaderVariable;
    (*desc).ShaderIndex = (*pass).ps.index as UINT;
    return S_OK;
}
unsafe extern "system" fn d3d10_effect_pass_GetAnnotationByIndex(iface: *mut ID3D10EffectPass, index: UINT) -> *mut ID3D10EffectVariable {
    let pass: *mut d3d10_effect_pass = impl_from_ID3D10EffectPass(iface);

    return d3d10_annotation_get_by_index(core::ptr::addr_of_mut!((*pass).annotations), index as ::core::ffi::c_uint);
}
unsafe extern "system" fn d3d10_effect_pass_GetAnnotationByName(iface: *mut ID3D10EffectPass, name: *const core::ffi::c_char) -> *mut ID3D10EffectVariable {
    let pass: *mut d3d10_effect_pass = impl_from_ID3D10EffectPass(iface);

    return d3d10_annotation_get_by_name(core::ptr::addr_of_mut!((*pass).annotations), name);
}
unsafe extern "C" fn update_buffer(device: *mut ID3D10Device, v: *mut d3d10_effect_variable) {
    let b: *mut d3d10_effect_buffer_variable = core::ptr::addr_of_mut!((*v).u.buffer);
    if (*b).changed == 0 {
        return;
    }
    ID3D10Device_UpdateSubresource(
        device,
        (*b).buffer as *mut ID3D10Resource,
        0,
        core::ptr::null(),
        (*b).local_buffer as *const core::ffi::c_void,
        (*v).data_size as UINT,
        0,
    );
    (*b).changed = (FALSE as i32);
}
unsafe extern "C" fn set_sampler(device: *mut ID3D10Device, shader_type: D3D10_SHADER_VARIABLE_TYPE, v: *mut d3d10_effect_variable, bind_point: UINT) {
    match shader_type {
        D3D10_SVT_VERTEXSHADER => {
            ID3D10Device_VSSetSamplers(device, bind_point, 1, core::ptr::addr_of_mut!((*v).u.state.object.sampler));
        }

        D3D10_SVT_PIXELSHADER => {
            ID3D10Device_PSSetSamplers(device, bind_point, 1, core::ptr::addr_of_mut!((*v).u.state.object.sampler));
        }

        D3D10_SVT_GEOMETRYSHADER => {
            ID3D10Device_GSSetSamplers(device, bind_point, 1, core::ptr::addr_of_mut!((*v).u.state.object.sampler));
        }

        _ => {
            WARN!(b"Incorrect shader type to bind sampler.\n\0".as_ptr() as PCHAR);
        }
    }
}
unsafe extern "C" fn apply_shader_resources(device: *mut ID3D10Device, v: *mut d3d10_effect_variable) {
    let sv: *mut d3d10_effect_shader_variable = &raw mut (*v).u.shader;
    let mut sr: *mut d3d10_effect_shader_resource;
    let mut rsrc_v: *mut d3d10_effect_variable;
    let mut srv: *mut *mut ID3D10ShaderResourceView;
    let mut i: UINT = 0;
    let mut j: UINT;
    while i < (*sv).resource_count {
        sr = (*sv).resources.offset(i as isize) as *mut d3d10_effect_shader_resource;
        rsrc_v = (*sr).variable as *mut d3d10_effect_variable;
        let mut go_srv = false;
        match (*sr).in_type {
            D3D10_SIT_CBUFFER => {
                update_buffer(device, rsrc_v);
                match (*(*v).type_).basetype {
                    D3D10_SVT_VERTEXSHADER => {
                        ID3D10Device_VSSetConstantBuffers(
                            device,
                            (*sr).bind_point as UINT,
                            1,
                            &raw mut (*rsrc_v).u.buffer.buffer,
                        );
                    }
                    D3D10_SVT_PIXELSHADER => {
                        ID3D10Device_PSSetConstantBuffers(
                            device,
                            (*sr).bind_point as UINT,
                            1,
                            &raw mut (*rsrc_v).u.buffer.buffer,
                        );
                    }
                    D3D10_SVT_GEOMETRYSHADER => {
                        ID3D10Device_GSSetConstantBuffers(
                            device,
                            (*sr).bind_point as UINT,
                            1,
                            &raw mut (*rsrc_v).u.buffer.buffer,
                        );
                    }
                    _ => {
                        WARN!(b"Incorrect shader type to bind constant buffer.\n\0".as_ptr() as PCHAR);
                    }
                }
            }
            D3D10_SIT_TEXTURE => {
                if (*(*rsrc_v).type_).basetype == D3D10_SVT_SAMPLER {
                    rsrc_v = (*rsrc_v).u.state.desc.sampler.texture as *mut d3d10_effect_variable;
                }
                go_srv = true;
            }
            D3D10_SIT_TBUFFER => {
                go_srv = true;
            }
            D3D10_SIT_SAMPLER => {
                if (*(*rsrc_v).type_).element_count == 0 {
                    set_sampler(device, (*(*v).type_).basetype, rsrc_v, (*sr).bind_point as UINT);
                } else {
                    j = 0;
                    while j < (*sr).bind_count {
                        set_sampler(
                            device,
                            (*(*v).type_).basetype,
                            (*rsrc_v).elements.offset(j as isize) as *mut d3d10_effect_variable,
                            (*sr).bind_point.wrapping_add(j),
                        );
                        j = j.wrapping_add(1);
                    }
                }
            }
            _ => {
                WARN!(b"Unhandled shader resource %#x.\n\0".as_ptr() as PCHAR, (*sr).in_type);
            }
        }
        if go_srv {
            if (*sr).in_type == D3D10_SIT_TBUFFER {
                update_buffer(device, rsrc_v);
                srv = &raw mut (*rsrc_v).u.buffer.resource_view;
            } else {
                srv = (*rsrc_v).u.resource.srv;
            }
            match (*(*v).type_).basetype {
                D3D10_SVT_VERTEXSHADER => {
                    ID3D10Device_VSSetShaderResources(device, (*sr).bind_point as UINT, (*sr).bind_count as UINT, srv);
                }
                D3D10_SVT_PIXELSHADER => {
                    ID3D10Device_PSSetShaderResources(device, (*sr).bind_point as UINT, (*sr).bind_count as UINT, srv);
                }
                D3D10_SVT_GEOMETRYSHADER => {
                    ID3D10Device_GSSetShaderResources(device, (*sr).bind_point as UINT, (*sr).bind_count as UINT, srv);
                }
                _ => {
                    WARN!(b"Incorrect shader type to bind shader resource view.\n\0".as_ptr() as PCHAR);
                }
            }
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn d3d10_effect_pass_set_shader(pass: *mut d3d10_effect_pass, shader_desc: *const d3d10_effect_pass_shader_desc) {
    let device: *mut ID3D10Device = (*(*(*pass).technique).effect).device;
    let mut v: *mut d3d10_effect_variable;

    v = d3d10_array_get_element((*shader_desc).shader, (*shader_desc).index);

    match (*(*v).type_).basetype {
        D3D10_SVT_VERTEXSHADER => {
            ID3D10Device_VSSetShader(device, (*v).u.shader.shader.vs);
        }
        D3D10_SVT_PIXELSHADER => {
            ID3D10Device_PSSetShader(device, (*v).u.shader.shader.ps);
        }
        D3D10_SVT_GEOMETRYSHADER => {
            ID3D10Device_GSSetShader(device, (*v).u.shader.shader.gs);
        }
        _ => {
            WARN!("Unexpected shader type %u.\n", (*(*v).type_).basetype);
        }
    }

    apply_shader_resources(device, v);
}

unsafe extern "system" fn d3d10_effect_pass_Apply(iface: *mut ID3D10EffectPass, flags: UINT) -> HRESULT {
    let pass: *mut d3d10_effect_pass = impl_from_ID3D10EffectPass(iface);
    let device: *mut ID3D10Device = (*(*(*pass).technique).effect).device;
    WINE_TRACE!("iface %p, flags %#x\n", iface, flags);
    if flags != 0 {
        WINE_FIXME!("Ignoring flags (%#x)\n", flags);
    }
    d3d10_effect_update_dependent_props(
        core::ptr::addr_of_mut!((*pass).dependencies),
        (pass).cast(),
    );
    if (*pass).vs.shader != core::ptr::addr_of_mut!(null_shader_variable) {
        d3d10_effect_pass_set_shader(pass, core::ptr::addr_of!((*pass).vs));
    }
    if (*pass).gs.shader != core::ptr::addr_of_mut!(null_shader_variable) {
        d3d10_effect_pass_set_shader(pass, core::ptr::addr_of!((*pass).gs));
    }
    if (*pass).ps.shader != core::ptr::addr_of_mut!(null_shader_variable) {
        d3d10_effect_pass_set_shader(pass, core::ptr::addr_of!((*pass).ps));
    }
    if !(*pass).rasterizer.is_null() {
        ID3D10Device_RSSetState(device, (*(*pass).rasterizer).u.state.object.rasterizer);
    }
    if !(*pass).depth_stencil.is_null() {
        ID3D10Device_OMSetDepthStencilState(
            device,
            (*(*pass).depth_stencil).u.state.object.depth_stencil,
            (*pass).stencil_ref,
        );
    }
    if !(*pass).blend.is_null() {
        ID3D10Device_OMSetBlendState(
            device,
            (*(*pass).blend).u.state.object.blend,
            core::ptr::addr_of_mut!((*pass).blend_factor) as *const FLOAT,
            (*pass).sample_mask,
        );
    }
    return S_OK;
}

unsafe extern "system" fn d3d10_effect_pass_ComputeStateBlockMask(
    iface: *mut ID3D10EffectPass,
    mask: *mut D3D10_STATE_BLOCK_MASK,
) -> HRESULT {
    let pass: *mut d3d10_effect_pass = impl_from_ID3D10EffectPass(iface);

    if (*pass).vs.shader != &raw mut null_shader_variable {
        D3D10StateBlockMaskEnableCapture(mask, D3D10_DST_VS, 0, 1);
    }
    if (*pass).ps.shader != &raw mut null_shader_variable {
        D3D10StateBlockMaskEnableCapture(mask, D3D10_DST_PS, 0, 1);
    }
    if (*pass).gs.shader != &raw mut null_shader_variable {
        D3D10StateBlockMaskEnableCapture(mask, D3D10_DST_GS, 0, 1);
    }
    if !(*pass).rasterizer.is_null() {
        D3D10StateBlockMaskEnableCapture(mask, D3D10_DST_RS_RASTERIZER_STATE, 0, 1);
    }
    if !(*pass).depth_stencil.is_null() {
        D3D10StateBlockMaskEnableCapture(mask, D3D10_DST_OM_DEPTH_STENCIL_STATE, 0, 1);
    }
    if !(*pass).blend.is_null() {
        D3D10StateBlockMaskEnableCapture(mask, D3D10_DST_OM_BLEND_STATE, 0, 1);
    }

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_variable_IsValid(iface: *mut ID3D10EffectVariable) -> BOOL {
    (impl_from_ID3D10EffectVariable(iface) != core::ptr::addr_of_mut!(null_variable)) as BOOL
}
unsafe extern "system" fn d3d10_effect_variable_GetType(iface: *mut ID3D10EffectVariable) -> *mut ID3D10EffectType {
    let mut This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    return core::ptr::addr_of_mut!((*(*This).type_).ID3D10EffectType_iface);
}
unsafe extern "system" fn d3d10_effect_variable_GetDesc(iface: *mut ID3D10EffectVariable, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    if (*(*iface).lpVtbl).IsValid.unwrap_unchecked()(iface) == 0 {
        WARN!(b"Null variable specified\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    if desc.is_null() {
        WARN!(b"Invalid argument specified\n\0".as_ptr() as PCHAR);
        return E_INVALIDARG;
    }

    memset(
        desc as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        (core::mem::size_of::<D3D10_EFFECT_VARIABLE_DESC>() as SIZE_T) as _,
    );
    (*desc).Name = (*v).name;
    (*desc).Semantic = (*v).semantic;
    (*desc).Flags = (*v).flag as UINT;
    (*desc).Annotations = (*v).annotations.count as UINT;
    (*desc).BufferOffset = (*v).buffer_offset as UINT;

    if ((*v).flag & D3D10_EFFECT_VARIABLE_EXPLICIT_BIND_POINT as uint32_t) != 0 {
        (*desc).ExplicitBindPoint = (*v).explicit_bind_point as UINT;
    }

    return S_OK;
}
unsafe extern "system" fn d3d10_effect_variable_GetAnnotationByIndex(
    iface: *mut ID3D10EffectVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    let var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);
    return d3d10_annotation_get_by_index(core::ptr::addr_of_mut!((*var).annotations), index);
}
unsafe extern "system" fn d3d10_effect_variable_GetAnnotationByName(
    iface: *mut ID3D10EffectVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    let var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    return d3d10_annotation_get_by_name(core::ptr::addr_of_mut!((*var).annotations), name);
}
unsafe extern "system" fn d3d10_effect_variable_GetMemberByIndex(
    iface: *mut ID3D10EffectVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);
    let mut m: *mut d3d10_effect_variable;

    if index >= (*(*This).type_).member_count {
        WARN!(b"Invalid index specified\n\0".as_ptr() as PCHAR);
        return core::ptr::addr_of_mut!(null_variable.ID3D10EffectVariable_iface);
    }

    m = (*This).members.offset(index as isize);

    return core::ptr::addr_of_mut!((*m).ID3D10EffectVariable_iface);
}
unsafe extern "system" fn d3d10_effect_variable_GetMemberByName(
    iface: *mut ID3D10EffectVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);
    let mut i: core::ffi::c_uint;

    if name.is_null() {
        WARN!(b"Invalid name specified\n\0".as_ptr() as PCHAR);
        return core::ptr::addr_of_mut!(null_variable.ID3D10EffectVariable_iface);
    }

    i = 0;
    while i < (*(*This).type_).member_count {
        let m: *mut d3d10_effect_variable = (*This).members.add(i as usize);

        if !(*m).name.is_null() && strcmp((*m).name, name) == 0 {
            return core::ptr::addr_of_mut!((*m).ID3D10EffectVariable_iface);
        }
        i = i.wrapping_add(1);
    }

    WARN!(b"Invalid name specified\n\0".as_ptr() as PCHAR);

    core::ptr::addr_of_mut!(null_variable.ID3D10EffectVariable_iface)
}
unsafe extern "system" fn d3d10_effect_variable_GetMemberBySemantic(
    iface: *mut ID3D10EffectVariable,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);
    let mut i: core::ffi::c_uint;

    if semantic.is_null() {
        WARN!(b"Invalid semantic specified\n\0".as_ptr() as PCHAR);
        return &raw mut null_variable.ID3D10EffectVariable_iface;
    }

    i = 0;
    while i < (*(*This).type_).member_count {
        let m: *mut d3d10_effect_variable = (*This).members.offset(i as isize);

        if !(*m).semantic.is_null() && stricmp((*m).semantic, semantic) == 0 {
            return &raw mut (*m).ID3D10EffectVariable_iface;
        }
        i = i.wrapping_add(1);
    }

    WARN!(b"Invalid semantic specified\n\0".as_ptr() as PCHAR);

    return &raw mut null_variable.ID3D10EffectVariable_iface;
}
unsafe extern "system" fn d3d10_effect_variable_GetElement(iface: *mut ID3D10EffectVariable, index: UINT) -> *mut ID3D10EffectVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);
    let mut v: *mut d3d10_effect_variable = core::ptr::null_mut();
    TRACE!(b"iface %p, index %u\n\0".as_ptr() as PCHAR, iface, index);
    if index >= (*(*This).type_).element_count {
        WARN!(b"Invalid index specified\n\0".as_ptr() as PCHAR);
        return &raw mut null_variable.ID3D10EffectVariable_iface;
    }
    v = (*This).elements.offset(index as isize);
    TRACE!(b"Returning element %p, %s\n\0".as_ptr() as PCHAR, v, debugstr_a((*v).name));
    return &raw mut (*v).ID3D10EffectVariable_iface;
}
unsafe extern "system" fn d3d10_effect_variable_GetParentConstantBuffer(
    iface: *mut ID3D10EffectVariable,
) -> *mut ID3D10EffectConstantBuffer {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    core::ptr::addr_of_mut!((*(*This).buffer).ID3D10EffectVariable_iface) as *mut ID3D10EffectConstantBuffer
}
unsafe extern "system" fn d3d10_effect_variable_AsScalar(
    iface: *mut ID3D10EffectVariable,
) -> *mut ID3D10EffectScalarVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    if (*This).ID3D10EffectVariable_iface.lpVtbl
        == &raw const d3d10_effect_scalar_variable_vtbl as *const ID3D10EffectVariableVtbl
    {
        return &raw mut (*This).ID3D10EffectVariable_iface as *mut ID3D10EffectScalarVariable;
    }
    return &raw mut null_scalar_variable.ID3D10EffectVariable_iface
        as *mut ID3D10EffectScalarVariable;
}
unsafe extern "system" fn d3d10_effect_variable_AsVector(
    iface: *mut ID3D10EffectVariable,
) -> *mut ID3D10EffectVectorVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    if (*This).ID3D10EffectVariable_iface.lpVtbl
        == &raw const d3d10_effect_vector_variable_vtbl as *const ID3D10EffectVariableVtbl
    {
        return &raw mut (*This).ID3D10EffectVariable_iface as *mut ID3D10EffectVectorVariable;
    }

    return &raw mut null_vector_variable.ID3D10EffectVariable_iface
        as *mut ID3D10EffectVectorVariable;
}
unsafe extern "system" fn d3d10_effect_variable_AsMatrix(
    iface: *mut ID3D10EffectVariable,
) -> *mut ID3D10EffectMatrixVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    if (*This).ID3D10EffectVariable_iface.lpVtbl
        == &raw const d3d10_effect_matrix_variable_vtbl as *const ID3D10EffectVariableVtbl
    {
        return &raw mut (*This).ID3D10EffectVariable_iface as *mut ID3D10EffectMatrixVariable;
    }

    return &raw mut null_matrix_variable.ID3D10EffectVariable_iface
        as *mut ID3D10EffectMatrixVariable;
}
unsafe extern "system" fn d3d10_effect_variable_AsString(iface: *mut ID3D10EffectVariable) -> *mut ID3D10EffectStringVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);
    if (*This).ID3D10EffectVariable_iface.lpVtbl
        == &raw const d3d10_effect_string_variable_vtbl as *const ID3D10EffectVariableVtbl
    {
        return &raw mut (*This).ID3D10EffectVariable_iface as *mut ID3D10EffectStringVariable;
    }
    return &raw mut null_string_variable.ID3D10EffectVariable_iface as *mut ID3D10EffectStringVariable;
}
unsafe extern "system" fn d3d10_effect_variable_AsShaderResource(
    iface: *mut ID3D10EffectVariable,
) -> *mut ID3D10EffectShaderResourceVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    if (*This).ID3D10EffectVariable_iface.lpVtbl
        == &raw const d3d10_effect_shader_resource_variable_vtbl as *const ID3D10EffectVariableVtbl
    {
        return &raw mut (*This).ID3D10EffectVariable_iface as *mut ID3D10EffectShaderResourceVariable;
    }

    return &raw mut null_shader_resource_variable.ID3D10EffectVariable_iface
        as *mut ID3D10EffectShaderResourceVariable;
}
unsafe extern "system" fn d3d10_effect_variable_AsRenderTargetView(
    iface: *mut ID3D10EffectVariable,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    if (*This).ID3D10EffectVariable_iface.lpVtbl
        == &raw const d3d10_effect_render_target_view_variable_vtbl as *const ID3D10EffectVariableVtbl
    {
        return &raw mut (*This).ID3D10EffectVariable_iface as *mut ID3D10EffectRenderTargetViewVariable;
    }

    &raw mut null_render_target_view_variable.ID3D10EffectVariable_iface as *mut ID3D10EffectRenderTargetViewVariable
}
unsafe extern "system" fn d3d10_effect_variable_AsDepthStencilView(
    iface: *mut ID3D10EffectVariable,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    if (*This).ID3D10EffectVariable_iface.lpVtbl
        == &raw const d3d10_effect_depth_stencil_view_variable_vtbl
            as *const ID3D10EffectVariableVtbl
    {
        return &raw mut (*This).ID3D10EffectVariable_iface
            as *mut ID3D10EffectDepthStencilViewVariable;
    }

    &raw mut null_depth_stencil_view_variable.ID3D10EffectVariable_iface
        as *mut ID3D10EffectDepthStencilViewVariable
}
unsafe extern "system" fn d3d10_effect_variable_AsConstantBuffer(
    iface: *mut ID3D10EffectVariable,
) -> *mut ID3D10EffectConstantBuffer {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    if (*This).ID3D10EffectVariable_iface.lpVtbl
        == &raw const d3d10_effect_constant_buffer_vtbl as *const ID3D10EffectVariableVtbl
    {
        return &raw mut (*This).ID3D10EffectVariable_iface as *mut ID3D10EffectConstantBuffer;
    }

    return &raw mut null_local_buffer.ID3D10EffectVariable_iface
        as *mut ID3D10EffectConstantBuffer;
}
unsafe extern "system" fn d3d10_effect_variable_AsShader(iface: *mut ID3D10EffectVariable) -> *mut ID3D10EffectShaderVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    if (*This).ID3D10EffectVariable_iface.lpVtbl == &raw const d3d10_effect_shader_variable_vtbl as *const ID3D10EffectVariableVtbl {
        return &raw mut (*This).ID3D10EffectVariable_iface as *mut ID3D10EffectShaderVariable;
    }

    &raw mut null_shader_variable.ID3D10EffectVariable_iface as *mut ID3D10EffectShaderVariable
}
unsafe extern "system" fn d3d10_effect_variable_AsBlend(iface: *mut ID3D10EffectVariable) -> *mut ID3D10EffectBlendVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);
    if (*This).ID3D10EffectVariable_iface.lpVtbl == &raw const d3d10_effect_blend_variable_vtbl as *const ID3D10EffectVariableVtbl {
        return &raw mut (*This).ID3D10EffectVariable_iface as *mut ID3D10EffectBlendVariable;
    }
    return &raw mut null_blend_variable.ID3D10EffectVariable_iface as *mut ID3D10EffectBlendVariable;
}
unsafe extern "system" fn d3d10_effect_variable_AsDepthStencil(iface: *mut ID3D10EffectVariable) -> *mut ID3D10EffectDepthStencilVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);
    if (*This).ID3D10EffectVariable_iface.lpVtbl
        == &raw const d3d10_effect_depth_stencil_variable_vtbl as *const ID3D10EffectVariableVtbl
    {
        return &raw mut (*This).ID3D10EffectVariable_iface as *mut ID3D10EffectDepthStencilVariable;
    }
    return &raw mut null_depth_stencil_variable.ID3D10EffectVariable_iface as *mut ID3D10EffectDepthStencilVariable;
}
unsafe extern "system" fn d3d10_effect_variable_AsRasterizer(iface: *mut ID3D10EffectVariable) -> *mut ID3D10EffectRasterizerVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);
    if (*This).ID3D10EffectVariable_iface.lpVtbl == &raw const d3d10_effect_rasterizer_variable_vtbl as *const ID3D10EffectVariableVtbl {
        return &raw mut (*This).ID3D10EffectVariable_iface as *mut ID3D10EffectRasterizerVariable;
    }
    return &raw mut null_rasterizer_variable.ID3D10EffectVariable_iface as *mut ID3D10EffectRasterizerVariable;
}
unsafe extern "system" fn d3d10_effect_variable_AsSampler(
    iface: *mut ID3D10EffectVariable,
) -> *mut ID3D10EffectSamplerVariable {
    let This: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    if (*This).ID3D10EffectVariable_iface.lpVtbl
        == &raw const d3d10_effect_sampler_variable_vtbl as *const ID3D10EffectVariableVtbl
    {
        return &raw mut (*This).ID3D10EffectVariable_iface as *mut ID3D10EffectSamplerVariable;
    }

    return &raw mut null_sampler_variable.ID3D10EffectVariable_iface
        as *mut ID3D10EffectSamplerVariable;
}

unsafe extern "system" fn d3d10_effect_variable_SetRawValue(iface: *mut ID3D10EffectVariable, data: *mut ::core::ffi::c_void, mut offset: UINT, mut count: UINT) -> HRESULT {
    let mut v: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);
    let mut is_buffer: BOOL;
    if (*(*iface).lpVtbl).IsValid.unwrap_unchecked()(iface) == 0 {
        WARN!(b"Invalid variable.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }
    is_buffer = ((*(*v).type_).basetype == D3D10_SVT_CBUFFER || (*(*v).type_).basetype == D3D10_SVT_TBUFFER) as BOOL;
    if (*(*v).type_).type_class == D3D10_SVC_OBJECT && is_buffer == 0 {
        WARN!(b"Not supported on object variables of type %s.\n\0".as_ptr() as PCHAR, debug_d3d10_shader_variable_type((*(*v).type_).basetype));
        return (D3DERR_INVALIDCALL) as HRESULT;
    }
    if is_buffer == 0 {
        offset = offset.wrapping_add((*v).buffer_offset as UINT);
        v = (*v).buffer;
    }
    memcpy((*v).u.buffer.local_buffer.offset(offset as isize) as *mut ::core::ffi::c_void, data, count as size_t);
    (*v).u.buffer.changed = (TRUE as i32);
    return S_OK;
}

unsafe extern "system" fn d3d10_effect_variable_GetRawValue(
    iface: *mut ID3D10EffectVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectVariable(iface);

    if (*(*iface).lpVtbl).IsValid.unwrap_unchecked()(iface) == 0 {
        WARN!(b"Invalid variable.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return E_FAIL;
    }

    return d3d10_effect_variable_get_raw_value(v, data, offset as ::core::ffi::c_uint, count as ::core::ffi::c_uint);
}
unsafe extern "C" fn impl_from_ID3D10EffectConstantBuffer(iface: *mut ID3D10EffectConstantBuffer) -> *mut d3d10_effect_variable {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d10_effect_variable, ID3D10EffectVariable_iface)) as *mut d3d10_effect_variable
}
unsafe extern "system" fn d3d10_effect_constant_buffer_IsValid(iface: *mut ID3D10EffectConstantBuffer) -> BOOL {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectConstantBuffer(iface);

    return (v != &raw mut null_local_buffer) as BOOL;
}
unsafe extern "system" fn d3d10_effect_constant_buffer_GetType(iface: *mut ID3D10EffectConstantBuffer) -> *mut ID3D10EffectType {
    return d3d10_effect_variable_GetType(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_GetDesc(iface: *mut ID3D10EffectConstantBuffer, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    return d3d10_effect_variable_GetDesc(iface as *mut ID3D10EffectVariable, desc);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_GetAnnotationByIndex(
    iface: *mut ID3D10EffectConstantBuffer,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_GetAnnotationByName(
    iface: *mut ID3D10EffectConstantBuffer,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetAnnotationByName(iface as *mut ID3D10EffectVariable, name)
}
unsafe extern "system" fn d3d10_effect_constant_buffer_GetMemberByIndex(
    iface: *mut ID3D10EffectConstantBuffer,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_GetMemberByName(
    iface: *mut ID3D10EffectConstantBuffer,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByName(iface as *mut ID3D10EffectVariable, name);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_GetMemberBySemantic(
    iface: *mut ID3D10EffectConstantBuffer,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberBySemantic(iface as *mut ID3D10EffectVariable, semantic);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_GetElement(iface: *mut ID3D10EffectConstantBuffer, index: UINT) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetElement(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_GetParentConstantBuffer(
    iface: *mut ID3D10EffectConstantBuffer,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_GetParentConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_AsScalar(iface: *mut ID3D10EffectConstantBuffer) -> *mut ID3D10EffectScalarVariable {
    return d3d10_effect_variable_AsScalar(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_AsVector(
    iface: *mut ID3D10EffectConstantBuffer,
) -> *mut ID3D10EffectVectorVariable {
    return d3d10_effect_variable_AsVector(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_AsMatrix(
    iface: *mut ID3D10EffectConstantBuffer,
) -> *mut ID3D10EffectMatrixVariable {
    return d3d10_effect_variable_AsMatrix(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_AsString(iface: *mut ID3D10EffectConstantBuffer) -> *mut ID3D10EffectStringVariable {
    return d3d10_effect_variable_AsString(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_AsShaderResource(
    iface: *mut ID3D10EffectConstantBuffer,
) -> *mut ID3D10EffectShaderResourceVariable {
    return d3d10_effect_variable_AsShaderResource(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_AsRenderTargetView(
    iface: *mut ID3D10EffectConstantBuffer,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    return d3d10_effect_variable_AsRenderTargetView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_AsDepthStencilView(
    iface: *mut ID3D10EffectConstantBuffer,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    return d3d10_effect_variable_AsDepthStencilView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_AsConstantBuffer(
    iface: *mut ID3D10EffectConstantBuffer,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_AsConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_AsShader(iface: *mut ID3D10EffectConstantBuffer) -> *mut ID3D10EffectShaderVariable {
    return d3d10_effect_variable_AsShader(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_AsBlend(iface: *mut ID3D10EffectConstantBuffer) -> *mut ID3D10EffectBlendVariable {
    return d3d10_effect_variable_AsBlend(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_AsDepthStencil(iface: *mut ID3D10EffectConstantBuffer) -> *mut ID3D10EffectDepthStencilVariable {
    return d3d10_effect_variable_AsDepthStencil(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_AsRasterizer(iface: *mut ID3D10EffectConstantBuffer) -> *mut ID3D10EffectRasterizerVariable {
    return d3d10_effect_variable_AsRasterizer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_AsSampler(
    iface: *mut ID3D10EffectConstantBuffer,
) -> *mut ID3D10EffectSamplerVariable {
    return d3d10_effect_variable_AsSampler(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_SetRawValue(iface: *mut ID3D10EffectConstantBuffer, data: *mut ::core::ffi::c_void, offset: UINT, count: UINT) -> HRESULT {
    return d3d10_effect_variable_SetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}

unsafe extern "system" fn d3d10_effect_constant_buffer_GetRawValue(
    iface: *mut ID3D10EffectConstantBuffer,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    return d3d10_effect_variable_GetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}
unsafe extern "system" fn d3d10_effect_constant_buffer_SetConstantBuffer(
    iface: *mut ID3D10EffectConstantBuffer,
    buffer: *mut ID3D10Buffer,
) -> HRESULT {
    // FIXME("iface %p, buffer %p stub!\n", iface, buffer);
    E_NOTIMPL
}

unsafe extern "system" fn d3d10_effect_constant_buffer_GetConstantBuffer(iface: *mut ID3D10EffectConstantBuffer, buffer: *mut *mut ID3D10Buffer) -> HRESULT {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectConstantBuffer(iface);

    if (*(*iface).lpVtbl).IsValid.unwrap_unchecked()(iface) == 0 {
        WARN!(b"Null variable specified.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return E_FAIL;
    }

    if (*(*v).type_).basetype as ::core::ffi::c_uint != D3D10_SVT_CBUFFER as ::core::ffi::c_uint {
        WARN!(
            b"Wrong variable type %s.\n\0".as_ptr() as *const ::core::ffi::c_char,
            debug_d3d10_shader_variable_type((*(*v).type_).basetype),
        );
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    *buffer = (*v).u.buffer.buffer;
    ID3D10Buffer_AddRef(*buffer);

    return S_OK;
}
unsafe extern "system" fn d3d10_effect_constant_buffer_SetTextureBuffer(
    iface: *mut ID3D10EffectConstantBuffer,
    view: *mut ID3D10ShaderResourceView,
) -> HRESULT {
    // FIXME("iface %p, view %p stub!\n", iface, view);
    E_NOTIMPL
}

unsafe extern "system" fn d3d10_effect_constant_buffer_GetTextureBuffer(iface: *mut ID3D10EffectConstantBuffer, view: *mut *mut ID3D10ShaderResourceView) -> HRESULT {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectConstantBuffer(iface);
    if ((*(*iface).lpVtbl).IsValid.unwrap_unchecked())(iface) == 0 {
        WARN!(b"Null variable specified.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }
    if (*(*v).type_).basetype != D3D10_SVT_TBUFFER {
        WARN!(b"Wrong variable type %s.\n\0".as_ptr() as PCHAR, debug_d3d10_shader_variable_type((*(*v).type_).basetype));
        return (D3DERR_INVALIDCALL) as HRESULT;
    }
    E_NOTIMPL
}
unsafe extern "C" fn get_value_as_bool(src_data: *mut core::ffi::c_void, src_type: D3D10_SHADER_VARIABLE_TYPE) -> BOOL {
    match src_type {
        D3D10_SVT_FLOAT | D3D10_SVT_INT | D3D10_SVT_UINT | D3D10_SVT_BOOL => {
            if *(src_data as *mut DWORD) != 0 {
                return -1;
            }
        }
        _ => {}
    }

    0
}
unsafe extern "C" fn get_value_as_int(src_data: *mut core::ffi::c_void, src_type: D3D10_SHADER_VARIABLE_TYPE) -> core::ffi::c_int {
    match src_type {
        D3D10_SVT_FLOAT => {
            return (*(src_data as *mut f32)) as core::ffi::c_int;
        }
        D3D10_SVT_INT | D3D10_SVT_UINT => {
            return *(src_data as *mut core::ffi::c_int);
        }
        D3D10_SVT_BOOL => {
            return get_value_as_bool(src_data, src_type) as core::ffi::c_int;
        }
        _ => {
            return 0;
        }
    }
}
unsafe extern "C" fn get_value_as_float(src_data: *mut core::ffi::c_void, src_type: D3D10_SHADER_VARIABLE_TYPE) -> f32 {
    match src_type {
        D3D10_SVT_FLOAT => {
            return *(src_data as *mut f32);
        }
        D3D10_SVT_INT | D3D10_SVT_UINT => {
            return *(src_data as *mut i32) as f32;
        }
        D3D10_SVT_BOOL => {
            return get_value_as_bool(src_data, src_type) as f32;
        }
        _ => {
            return 0.0f32;
        }
    }
}
unsafe extern "C" fn get_vector_as_type(
    dst_data: *mut BYTE,
    dst_type: D3D_SHADER_VARIABLE_TYPE,
    src_data: *mut BYTE,
    src_type: D3D_SHADER_VARIABLE_TYPE,
    count: ::core::ffi::c_uint,
) {
    let mut src_data_dword: *mut DWORD = src_data as *mut DWORD;
    let mut dst_data_dword: *mut DWORD = dst_data as *mut DWORD;
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < count {
        if dst_type as ::core::ffi::c_uint == src_type as ::core::ffi::c_uint {
            *dst_data_dword = *src_data_dword;
        } else {
            match dst_type as ::core::ffi::c_uint {
                D3D10_SVT_FLOAT => {
                    *(dst_data_dword as *mut ::core::ffi::c_float) = get_value_as_float(
                        src_data_dword as *mut ::core::ffi::c_void,
                        src_type as D3D10_SHADER_VARIABLE_TYPE,
                    );
                }
                D3D10_SVT_INT | D3D10_SVT_UINT => {
                    *(dst_data_dword as *mut ::core::ffi::c_int) = get_value_as_int(
                        src_data_dword as *mut ::core::ffi::c_void,
                        src_type as D3D10_SHADER_VARIABLE_TYPE,
                    );
                }
                D3D10_SVT_BOOL => {
                    *(dst_data_dword as *mut BOOL) = get_value_as_bool(
                        src_data_dword as *mut ::core::ffi::c_void,
                        src_type as D3D10_SHADER_VARIABLE_TYPE,
                    );
                }
                _ => {
                    *dst_data_dword = 0 as DWORD;
                }
            }
        }
        i = i.wrapping_add(1);
        dst_data_dword = dst_data_dword.offset(1);
        src_data_dword = src_data_dword.offset(1);
    }
}
unsafe extern "C" fn write_variable_to_buffer(variable: *mut d3d10_effect_variable, src: *mut core::ffi::c_void, src_type: D3D_SHADER_VARIABLE_TYPE) {
    let dst: *mut BYTE = (*(*variable).buffer).u.buffer.local_buffer.offset((*variable).buffer_offset as isize);
    let dst_type: D3D_SHADER_VARIABLE_TYPE = (*(*variable).type_).basetype as D3D_SHADER_VARIABLE_TYPE;
    get_vector_as_type(dst, dst_type, src as *mut BYTE, src_type, (*(*variable).type_).column_count);
    (*(*variable).buffer).u.buffer.changed = TRUE as BOOL;
}
unsafe extern "C" fn write_variable_array_to_buffer(
    variable: *mut d3d10_effect_variable,
    src: *mut core::ffi::c_void,
    src_type: D3D_SHADER_VARIABLE_TYPE,
    offset: ::core::ffi::c_uint,
    count: ::core::ffi::c_uint,
) {
    let mut count = count;
    let mut dst: *mut BYTE = (*(*variable).buffer)
        .u
        .buffer
        .local_buffer
        .offset((*variable).buffer_offset as isize);
    let dst_type: D3D_SHADER_VARIABLE_TYPE = (*(*variable).type_).basetype as D3D_SHADER_VARIABLE_TYPE;
    let mut element_size: ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint;
    let mut cur_element: *mut BYTE = src as *mut BYTE;

    if (*(*variable).type_).element_count == 0 {
        write_variable_to_buffer(variable, src, src_type);
        return;
    }

    if offset >= (*(*variable).type_).element_count {
        WARN!(
            b"Offset %u larger than element count %u, ignoring.\n\0".as_ptr() as PCHAR,
            offset,
            (*(*variable).type_).element_count,
        );
        return;
    }

    if count > (*(*variable).type_).element_count.wrapping_sub(offset) {
        WARN!(
            b"Offset %u, count %u overruns the variable (element count %u), fixing up.\n\0".as_ptr() as PCHAR,
            offset,
            count,
            (*(*variable).type_).element_count,
        );
        count = (*(*variable).type_).element_count.wrapping_sub(offset);
    }

    element_size = (*(*(*variable).type_).elementtype).size_packed;
    dst = dst.offset((*(*variable).type_).stride.wrapping_mul(offset) as isize);

    i = 0;
    while i < count {
        get_vector_as_type(
            dst,
            dst_type,
            cur_element,
            src_type,
            (*(*variable).type_).column_count,
        );
        cur_element = cur_element.offset(element_size as isize);
        dst = dst.offset((*(*variable).type_).stride as isize);
        i = i.wrapping_add(1);
    }

    (*(*variable).buffer).u.buffer.changed = TRUE as BOOL;
}
unsafe extern "C" fn read_variable_from_buffer(variable: *mut d3d10_effect_variable, dst: *mut ::core::ffi::c_void, dst_type: D3D_SHADER_VARIABLE_TYPE) {
    let src: *mut BYTE = (*(*variable).buffer).u.buffer.local_buffer.offset((*variable).buffer_offset as isize);
    let src_type: D3D_SHADER_VARIABLE_TYPE = (*(*variable).type_).basetype as D3D_SHADER_VARIABLE_TYPE;
    get_vector_as_type(dst as *mut BYTE, dst_type, src, src_type, (*(*variable).type_).column_count);
}
unsafe extern "C" fn read_variable_array_from_buffer(
    variable: *mut d3d10_effect_variable,
    dst: *mut ::core::ffi::c_void,
    dst_type: D3D_SHADER_VARIABLE_TYPE,
    offset: ::core::ffi::c_uint,
    mut count: ::core::ffi::c_uint,
) {
    let mut src: *mut BYTE = (*(*variable).buffer)
        .u
        .buffer
        .local_buffer
        .offset((*variable).buffer_offset as isize);
    let src_type: D3D_SHADER_VARIABLE_TYPE =
        (*(*variable).type_).basetype as D3D_SHADER_VARIABLE_TYPE;
    let mut element_size: ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint = 0;
    let mut cur_element: *mut BYTE = dst as *mut BYTE;

    if (*(*variable).type_).element_count == 0 {
        read_variable_from_buffer(variable, dst, dst_type);
        return;
    }

    if offset >= (*(*variable).type_).element_count {
        WINE_WARN!("Offset %u larger than element count %u, ignoring.\n", offset, (*(*variable).type_).element_count);
        return;
    }

    if count > (*(*variable).type_).element_count.wrapping_sub(offset) {
        WINE_WARN!("Offset %u, count %u overruns the variable (element count %u), fixing up.\n", offset, count, (*(*variable).type_).element_count);
        count = (*(*variable).type_).element_count.wrapping_sub(offset);
    }

    element_size = (*(*(*variable).type_).elementtype).size_packed;
    src = src.offset((*(*variable).type_).stride.wrapping_mul(offset) as isize);

    while i < count {
        get_vector_as_type(
            cur_element,
            dst_type,
            src,
            src_type,
            (*(*variable).type_).column_count,
        );
        cur_element = cur_element.offset(element_size as isize);
        src = src.offset((*(*variable).type_).stride as isize);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn impl_from_ID3D10EffectScalarVariable(iface: *mut ID3D10EffectScalarVariable) -> *mut d3d10_effect_variable {
    (iface as usize).wrapping_sub(core::mem::offset_of!(d3d10_effect_variable, ID3D10EffectVariable_iface) as usize) as *mut d3d10_effect_variable
}

unsafe extern "system" fn d3d10_effect_scalar_variable_IsValid(iface: *mut ID3D10EffectScalarVariable) -> BOOL {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectScalarVariable(iface);

    return (v != core::ptr::addr_of_mut!(null_scalar_variable)) as BOOL;
}
unsafe extern "system" fn d3d10_effect_scalar_variable_GetType(iface: *mut ID3D10EffectScalarVariable) -> *mut ID3D10EffectType {
    return d3d10_effect_variable_GetType(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_GetDesc(iface: *mut ID3D10EffectScalarVariable, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    return d3d10_effect_variable_GetDesc(iface as *mut ID3D10EffectVariable, desc);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_GetAnnotationByIndex(
    iface: *mut ID3D10EffectScalarVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetAnnotationByIndex(iface as *mut ID3D10EffectVariable, index)
}
unsafe extern "system" fn d3d10_effect_scalar_variable_GetAnnotationByName(
    iface: *mut ID3D10EffectScalarVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByName(iface as *mut ID3D10EffectVariable, name);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_GetMemberByIndex(
    iface: *mut ID3D10EffectScalarVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_GetMemberByName(
    iface: *mut ID3D10EffectScalarVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByName(iface as *mut ID3D10EffectVariable, name);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_GetMemberBySemantic(
    iface: *mut ID3D10EffectScalarVariable,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberBySemantic(iface as *mut ID3D10EffectVariable, semantic)
}
unsafe extern "system" fn d3d10_effect_scalar_variable_GetElement(iface: *mut ID3D10EffectScalarVariable, index: UINT) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetElement(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_GetParentConstantBuffer(
    iface: *mut ID3D10EffectScalarVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_GetParentConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_AsScalar(
    iface: *mut ID3D10EffectScalarVariable,
) -> *mut ID3D10EffectScalarVariable {
    return d3d10_effect_variable_AsScalar(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_AsVector(
    iface: *mut ID3D10EffectScalarVariable,
) -> *mut ID3D10EffectVectorVariable {
    return d3d10_effect_variable_AsVector(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_AsMatrix(
    iface: *mut ID3D10EffectScalarVariable,
) -> *mut ID3D10EffectMatrixVariable {
    return d3d10_effect_variable_AsMatrix(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_AsString(iface: *mut ID3D10EffectScalarVariable) -> *mut ID3D10EffectStringVariable {
    return d3d10_effect_variable_AsString(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_AsShaderResource(
    iface: *mut ID3D10EffectScalarVariable,
) -> *mut ID3D10EffectShaderResourceVariable {
    return d3d10_effect_variable_AsShaderResource(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_AsRenderTargetView(
    iface: *mut ID3D10EffectScalarVariable,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    return d3d10_effect_variable_AsRenderTargetView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_AsDepthStencilView(
    iface: *mut ID3D10EffectScalarVariable,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    return d3d10_effect_variable_AsDepthStencilView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_AsConstantBuffer(
    iface: *mut ID3D10EffectScalarVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_AsConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_AsShader(iface: *mut ID3D10EffectScalarVariable) -> *mut ID3D10EffectShaderVariable {
    return d3d10_effect_variable_AsShader(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_AsBlend(iface: *mut ID3D10EffectScalarVariable) -> *mut ID3D10EffectBlendVariable {
    return d3d10_effect_variable_AsBlend(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_AsDepthStencil(iface: *mut ID3D10EffectScalarVariable) -> *mut ID3D10EffectDepthStencilVariable {
    return d3d10_effect_variable_AsDepthStencil(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_AsRasterizer(iface: *mut ID3D10EffectScalarVariable) -> *mut ID3D10EffectRasterizerVariable {
    return d3d10_effect_variable_AsRasterizer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_AsSampler(
    iface: *mut ID3D10EffectScalarVariable,
) -> *mut ID3D10EffectSamplerVariable {
    return d3d10_effect_variable_AsSampler(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_SetRawValue(iface: *mut ID3D10EffectScalarVariable, data: *mut ::core::ffi::c_void, offset: UINT, count: UINT) -> HRESULT {
    d3d10_effect_variable_SetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count)
}
unsafe extern "system" fn d3d10_effect_scalar_variable_GetRawValue(
    iface: *mut ID3D10EffectScalarVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    return d3d10_effect_variable_GetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}
unsafe extern "system" fn d3d10_effect_scalar_variable_SetFloat(iface: *mut ID3D10EffectScalarVariable, value: f32) -> HRESULT {
    let mut value = value;
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectScalarVariable(iface);

    write_variable_to_buffer(effect_var, core::ptr::addr_of_mut!(value) as *mut core::ffi::c_void, D3D10_SVT_FLOAT);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_scalar_variable_GetFloat(iface: *mut ID3D10EffectScalarVariable, value: *mut f32) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectScalarVariable(iface);

    read_variable_from_buffer(effect_var, value as *mut ::core::ffi::c_void, D3D10_SVT_FLOAT);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_scalar_variable_SetFloatArray(iface: *mut ID3D10EffectScalarVariable, values: *mut f32, offset: UINT, count: UINT) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectScalarVariable(iface);

    write_variable_array_to_buffer(effect_var, values as *mut core::ffi::c_void, D3D10_SVT_FLOAT, 0, count);

    S_OK
}

unsafe extern "system" fn d3d10_effect_scalar_variable_GetFloatArray(
    iface: *mut ID3D10EffectScalarVariable,
    values: *mut f32,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectScalarVariable(iface);

    read_variable_array_from_buffer(effect_var, values as *mut ::core::ffi::c_void, D3D10_SVT_FLOAT, 0, count);

    S_OK
}
unsafe extern "system" fn d3d10_effect_scalar_variable_SetInt(iface: *mut ID3D10EffectScalarVariable, mut value: core::ffi::c_int) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectScalarVariable(iface);
    write_variable_to_buffer(effect_var, core::ptr::addr_of_mut!(value) as *mut core::ffi::c_void, D3D10_SVT_INT);
    return S_OK;
}

unsafe extern "system" fn d3d10_effect_scalar_variable_GetInt(iface: *mut ID3D10EffectScalarVariable, value: *mut core::ffi::c_int) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectScalarVariable(iface);

    read_variable_from_buffer(effect_var, value as *mut ::core::ffi::c_void, D3D10_SVT_INT);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_scalar_variable_SetIntArray(iface: *mut ID3D10EffectScalarVariable, values: *mut core::ffi::c_int, offset: UINT, count: UINT) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectScalarVariable(iface);
    write_variable_array_to_buffer(effect_var, values as *mut core::ffi::c_void, D3D10_SVT_INT, 0, count);
    return S_OK;
}

unsafe extern "system" fn d3d10_effect_scalar_variable_GetIntArray(iface: *mut ID3D10EffectScalarVariable, values: *mut ::core::ffi::c_int, offset: UINT, count: UINT) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectScalarVariable(iface);
    read_variable_array_from_buffer(effect_var, values as *mut ::core::ffi::c_void, D3D10_SVT_INT, 0, count);
    S_OK
}

unsafe extern "system" fn d3d10_effect_scalar_variable_SetBool(iface: *mut ID3D10EffectScalarVariable, mut value: BOOL) -> HRESULT {
    let mut effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectScalarVariable(iface);

    write_variable_to_buffer(effect_var, core::ptr::addr_of_mut!(value) as *mut core::ffi::c_void, D3D10_SVT_BOOL);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_scalar_variable_GetBool(iface: *mut ID3D10EffectScalarVariable, value: *mut BOOL) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectScalarVariable(iface);

    read_variable_from_buffer(effect_var, value as *mut ::core::ffi::c_void, D3D10_SVT_BOOL);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_scalar_variable_SetBoolArray(iface: *mut ID3D10EffectScalarVariable, values: *mut BOOL, offset: UINT, count: UINT) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectScalarVariable(iface);

    write_variable_array_to_buffer(effect_var, values as *mut core::ffi::c_void, D3D10_SVT_BOOL, 0, count as ::core::ffi::c_uint);

    S_OK
}

unsafe extern "system" fn d3d10_effect_scalar_variable_GetBoolArray(iface: *mut ID3D10EffectScalarVariable, values: *mut BOOL, offset: UINT, count: UINT) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectScalarVariable(iface);
    read_variable_array_from_buffer(effect_var, values as *mut ::core::ffi::c_void, D3D10_SVT_BOOL, 0 as ::core::ffi::c_uint, count as ::core::ffi::c_uint);
    S_OK
}
unsafe extern "C" fn impl_from_ID3D10EffectVectorVariable(iface: *mut ID3D10EffectVectorVariable) -> *mut d3d10_effect_variable {
    (iface as ULONG_PTR).wrapping_sub(core::mem::offset_of!(d3d10_effect_variable, ID3D10EffectVariable_iface) as ULONG_PTR) as *mut d3d10_effect_variable
}
unsafe extern "system" fn d3d10_effect_vector_variable_IsValid(iface: *mut ID3D10EffectVectorVariable) -> BOOL {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectVectorVariable(iface);

    return (v != core::ptr::addr_of_mut!(null_vector_variable)) as BOOL;
}
unsafe extern "system" fn d3d10_effect_vector_variable_GetType(iface: *mut ID3D10EffectVectorVariable) -> *mut ID3D10EffectType {
    return d3d10_effect_variable_GetType(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_GetDesc(iface: *mut ID3D10EffectVectorVariable, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    return d3d10_effect_variable_GetDesc(iface as *mut ID3D10EffectVariable, desc);
}
unsafe extern "system" fn d3d10_effect_vector_variable_GetAnnotationByIndex(
    iface: *mut ID3D10EffectVectorVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_vector_variable_GetAnnotationByName(
    iface: *mut ID3D10EffectVectorVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetAnnotationByName(iface as *mut ID3D10EffectVariable, name)
}
unsafe extern "system" fn d3d10_effect_vector_variable_GetMemberByIndex(
    iface: *mut ID3D10EffectVectorVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_vector_variable_GetMemberByName(
    iface: *mut ID3D10EffectVectorVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberByName(iface as *mut ID3D10EffectVariable, name)
}
unsafe extern "system" fn d3d10_effect_vector_variable_GetMemberBySemantic(
    iface: *mut ID3D10EffectVectorVariable,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberBySemantic(iface as *mut ID3D10EffectVariable, semantic)
}
unsafe extern "system" fn d3d10_effect_vector_variable_GetElement(iface: *mut ID3D10EffectVectorVariable, index: UINT) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetElement(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_vector_variable_GetParentConstantBuffer(
    iface: *mut ID3D10EffectVectorVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_GetParentConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_AsScalar(
    iface: *mut ID3D10EffectVectorVariable,
) -> *mut ID3D10EffectScalarVariable {
    return d3d10_effect_variable_AsScalar(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_AsVector(
    iface: *mut ID3D10EffectVectorVariable,
) -> *mut ID3D10EffectVectorVariable {
    return d3d10_effect_variable_AsVector(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_AsMatrix(
    iface: *mut ID3D10EffectVectorVariable,
) -> *mut ID3D10EffectMatrixVariable {
    return d3d10_effect_variable_AsMatrix(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_AsString(iface: *mut ID3D10EffectVectorVariable) -> *mut ID3D10EffectStringVariable {
    return d3d10_effect_variable_AsString(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_AsShaderResource(
    iface: *mut ID3D10EffectVectorVariable,
) -> *mut ID3D10EffectShaderResourceVariable {
    return d3d10_effect_variable_AsShaderResource(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_AsRenderTargetView(
    iface: *mut ID3D10EffectVectorVariable,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    return d3d10_effect_variable_AsRenderTargetView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_AsDepthStencilView(
    iface: *mut ID3D10EffectVectorVariable,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    return d3d10_effect_variable_AsDepthStencilView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_AsConstantBuffer(
    iface: *mut ID3D10EffectVectorVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_AsConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_AsShader(iface: *mut ID3D10EffectVectorVariable) -> *mut ID3D10EffectShaderVariable {
    return d3d10_effect_variable_AsShader(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_AsBlend(iface: *mut ID3D10EffectVectorVariable) -> *mut ID3D10EffectBlendVariable {
    return d3d10_effect_variable_AsBlend(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_AsDepthStencil(iface: *mut ID3D10EffectVectorVariable) -> *mut ID3D10EffectDepthStencilVariable {
    return d3d10_effect_variable_AsDepthStencil(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_AsRasterizer(iface: *mut ID3D10EffectVectorVariable) -> *mut ID3D10EffectRasterizerVariable {
    return d3d10_effect_variable_AsRasterizer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_AsSampler(
    iface: *mut ID3D10EffectVectorVariable,
) -> *mut ID3D10EffectSamplerVariable {
    return d3d10_effect_variable_AsSampler(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_vector_variable_SetRawValue(iface: *mut ID3D10EffectVectorVariable, data: *mut ::core::ffi::c_void, offset: UINT, count: UINT) -> HRESULT {
    return d3d10_effect_variable_SetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}
unsafe extern "system" fn d3d10_effect_vector_variable_GetRawValue(
    iface: *mut ID3D10EffectVectorVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    d3d10_effect_variable_GetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count)
}

unsafe extern "system" fn d3d10_effect_vector_variable_SetBoolVector(iface: *mut ID3D10EffectVectorVariable, value: *mut BOOL) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVectorVariable(iface);

    write_variable_to_buffer(effect_var, value as *mut core::ffi::c_void, D3D10_SVT_BOOL);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_vector_variable_SetIntVector(iface: *mut ID3D10EffectVectorVariable, value: *mut core::ffi::c_int) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVectorVariable(iface);

    write_variable_to_buffer(effect_var, value as *mut core::ffi::c_void, D3D10_SVT_INT);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_vector_variable_SetFloatVector(iface: *mut ID3D10EffectVectorVariable, value: *mut f32) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVectorVariable(iface);
    write_variable_to_buffer(effect_var, value as *mut core::ffi::c_void, D3D10_SVT_FLOAT);
    S_OK
}

unsafe extern "system" fn d3d10_effect_vector_variable_GetBoolVector(iface: *mut ID3D10EffectVectorVariable, value: *mut BOOL) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVectorVariable(iface);
    read_variable_from_buffer(effect_var, value as *mut ::core::ffi::c_void, D3D10_SVT_BOOL);
    return S_OK;
}

unsafe extern "system" fn d3d10_effect_vector_variable_GetIntVector(iface: *mut ID3D10EffectVectorVariable, value: *mut ::core::ffi::c_int) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVectorVariable(iface);

    read_variable_from_buffer(effect_var, value as *mut ::core::ffi::c_void, D3D10_SVT_INT);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_vector_variable_GetFloatVector(iface: *mut ID3D10EffectVectorVariable, value: *mut f32) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVectorVariable(iface);

    read_variable_from_buffer(effect_var, value as *mut ::core::ffi::c_void, D3D10_SVT_FLOAT);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_vector_variable_SetBoolVectorArray(
    iface: *mut ID3D10EffectVectorVariable,
    values: *mut BOOL,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVectorVariable(iface);

    write_variable_array_to_buffer(effect_var, values as *mut core::ffi::c_void, D3D10_SVT_BOOL, offset, count);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_vector_variable_SetIntVectorArray(iface: *mut ID3D10EffectVectorVariable, values: *mut core::ffi::c_int, offset: UINT, count: UINT) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVectorVariable(iface);
    write_variable_array_to_buffer(effect_var, values as *mut core::ffi::c_void, D3D10_SVT_INT, offset, count);
    return S_OK;
}

unsafe extern "system" fn d3d10_effect_vector_variable_SetFloatVectorArray(iface: *mut ID3D10EffectVectorVariable, values: *mut f32, offset: UINT, count: UINT) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVectorVariable(iface);

    write_variable_array_to_buffer(effect_var, values as *mut core::ffi::c_void, D3D10_SVT_FLOAT, offset as core::ffi::c_uint, count as core::ffi::c_uint);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_vector_variable_GetBoolVectorArray(iface: *mut ID3D10EffectVectorVariable, values: *mut BOOL, offset: UINT, count: UINT) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVectorVariable(iface);
    read_variable_array_from_buffer(effect_var, values as *mut ::core::ffi::c_void, D3D10_SVT_BOOL, offset, count);
    return S_OK;
}

unsafe extern "system" fn d3d10_effect_vector_variable_GetIntVectorArray(
    iface: *mut ID3D10EffectVectorVariable,
    values: *mut ::core::ffi::c_int,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVectorVariable(iface);

    read_variable_array_from_buffer(
        effect_var,
        values as *mut ::core::ffi::c_void,
        D3D10_SVT_INT,
        offset as ::core::ffi::c_uint,
        count as ::core::ffi::c_uint,
    );

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_vector_variable_GetFloatVectorArray(iface: *mut ID3D10EffectVectorVariable, values: *mut ::core::ffi::c_float, offset: UINT, count: UINT) -> HRESULT {
    let effect_var: *mut d3d10_effect_variable = impl_from_ID3D10EffectVectorVariable(iface);
    read_variable_array_from_buffer(effect_var, values as *mut ::core::ffi::c_void, D3D10_SVT_FLOAT, offset as ::core::ffi::c_uint, count as ::core::ffi::c_uint);
    S_OK
}
unsafe extern "C" fn write_matrix_to_buffer(
    variable: *mut d3d10_effect_variable,
    dst_void: *mut ::core::ffi::c_void,
    src: *mut d3d10_matrix,
    transpose: BOOL,
) {
    let mut col_count: ::core::ffi::c_uint = if transpose == 0 {
        (*(*variable).type_).column_count
    } else {
        (*(*variable).type_).row_count
    };
    let mut row_count: ::core::ffi::c_uint = if transpose == 0 {
        (*(*variable).type_).row_count
    } else {
        (*(*variable).type_).column_count
    };
    let mut major: BOOL = ((*(*variable).type_).type_class as ::core::ffi::c_uint
        == D3D10_SVC_MATRIX_COLUMNS as ::core::ffi::c_uint) as ::core::ffi::c_int;
    let dst: *mut ::core::ffi::c_float = dst_void as *mut ::core::ffi::c_float;
    let mut row: ::core::ffi::c_uint = 0;
    let mut col: ::core::ffi::c_uint = 0;
    if transpose != 0 {
        major = (major == 0) as ::core::ffi::c_int as BOOL;
    }
    if major != 0 {
        col = 0 as ::core::ffi::c_uint;
        while col < col_count {
            row = 0 as ::core::ffi::c_uint;
            while row < row_count {
                *dst.offset(
                    col.wrapping_mul(4 as ::core::ffi::c_uint)
                        .wrapping_add(row) as isize,
                ) = (*src).m[row as usize][col as usize];
                row = row.wrapping_add(1);
            }
            col = col.wrapping_add(1);
        }
    } else {
        row = 0 as ::core::ffi::c_uint;
        while row < row_count {
            col = 0 as ::core::ffi::c_uint;
            while col < col_count {
                *dst.offset(
                    row.wrapping_mul(4 as ::core::ffi::c_uint)
                        .wrapping_add(col) as isize,
                ) = (*src).m[row as usize][col as usize];
                col = col.wrapping_add(1);
            }
            row = row.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn write_matrix_variable_to_buffer(variable: *mut d3d10_effect_variable, src_data: *mut ::core::ffi::c_void, transpose: BOOL) {
    let dst: *mut BYTE = (*(*variable).buffer)
        .u
        .buffer
        .local_buffer
        .offset((*variable).buffer_offset as isize);
    write_matrix_to_buffer(
        variable,
        dst as *mut ::core::ffi::c_void,
        src_data as *mut d3d10_matrix,
        transpose,
    );
    (*(*variable).buffer).u.buffer.changed = (TRUE as i32);
}
unsafe extern "C" fn write_matrix_variable_array_to_buffer(
    variable: *mut d3d10_effect_variable,
    src_data: *mut ::core::ffi::c_void,
    offset: ::core::ffi::c_uint,
    mut count: ::core::ffi::c_uint,
    transpose: BOOL,
) {
    let mut dst: *mut BYTE = (*(*variable).buffer)
        .u
        .buffer
        .local_buffer
        .offset((*variable).buffer_offset as isize);
    let src: *mut d3d10_matrix = src_data as *mut d3d10_matrix;
    let mut i: ::core::ffi::c_uint = 0;

    if (*(*variable).type_).element_count == 0 {
        write_matrix_variable_to_buffer(variable, src_data, transpose);
        return;
    }

    if offset >= (*(*variable).type_).element_count {
        WARN!(
            b"Offset %u larger than element count %u, ignoring.\n\0".as_ptr() as PCHAR,
            offset,
            (*(*variable).type_).element_count,
        );
        return;
    }

    if count > (*(*variable).type_).element_count.wrapping_sub(offset) {
        WARN!(
            b"Offset %u, count %u overruns the variable (element count %u), fixing up.\n\0"
                .as_ptr() as PCHAR,
            offset,
            count,
            (*(*variable).type_).element_count,
        );
        count = (*(*variable).type_).element_count.wrapping_sub(offset);
    }

    if offset != 0 {
        dst = dst.offset((*(*variable).type_).stride.wrapping_mul(offset) as isize);
    }

    while i < count {
        write_matrix_to_buffer(
            variable,
            dst as *mut ::core::ffi::c_void,
            src.offset(i as isize),
            transpose,
        );
        dst = dst.offset((*(*variable).type_).stride as isize);
        i = i.wrapping_add(1);
    }

    (*(*variable).buffer).u.buffer.changed = (TRUE as i32);
}
unsafe extern "C" fn read_matrix_from_buffer(
    variable: *mut d3d10_effect_variable,
    src_void: *mut core::ffi::c_void,
    dst: *mut d3d10_matrix,
    transpose: BOOL,
) {
    let col_count: core::ffi::c_uint = if transpose == 0 {
        (*(*variable).type_).column_count
    } else {
        (*(*variable).type_).row_count
    };
    let row_count: core::ffi::c_uint = if transpose == 0 {
        (*(*variable).type_).row_count
    } else {
        (*(*variable).type_).column_count
    };
    let mut major: BOOL = ((*(*variable).type_).type_class as core::ffi::c_uint
        == D3D10_SVC_MATRIX_COLUMNS) as BOOL;
    let src: *mut core::ffi::c_float = src_void as *mut core::ffi::c_float;
    let mut row: core::ffi::c_uint;
    let mut col: core::ffi::c_uint;

    if transpose != 0 {
        major = (major == 0) as BOOL;
    }

    if major != 0 {
        col = 0;
        while col < col_count {
            row = 0;
            while row < row_count {
                (*dst).m[row as usize][col as usize] =
                    *src.offset((col.wrapping_mul(4)).wrapping_add(row) as isize);
                row = row.wrapping_add(1);
            }
            col = col.wrapping_add(1);
        }
    } else {
        row = 0;
        while row < row_count {
            col = 0;
            while col < col_count {
                (*dst).m[row as usize][col as usize] =
                    *src.offset((row.wrapping_mul(4)).wrapping_add(col) as isize);
                col = col.wrapping_add(1);
            }
            row = row.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn read_matrix_variable_from_buffer(variable: *mut d3d10_effect_variable, dst: *mut core::ffi::c_void, transpose: BOOL) {
    let src: *mut BYTE = (*(*variable).buffer).u.buffer.local_buffer.offset((*variable).buffer_offset as isize);

    read_matrix_from_buffer(variable, src as *mut core::ffi::c_void, dst as *mut d3d10_matrix, transpose);
}
unsafe extern "C" fn read_matrix_variable_array_from_buffer(
    variable: *mut d3d10_effect_variable,
    dst_data: *mut core::ffi::c_void,
    offset: UINT,
    mut count: UINT,
    transpose: BOOL,
) {
    let mut src: *mut BYTE = (*(*variable).buffer)
        .u
        .buffer
        .local_buffer
        .offset((*variable).buffer_offset as isize);
    let dst: *mut d3d10_matrix = dst_data as *mut d3d10_matrix;
    let mut i: UINT = 0;

    if (*(*variable).type_).element_count == 0 {
        read_matrix_variable_from_buffer(variable, dst_data, transpose);
        return;
    }

    if offset >= (*(*variable).type_).element_count {
        WARN!(
            b"Offset %u larger than element count %u, ignoring.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            offset,
            (*(*variable).type_).element_count,
        );
        return;
    }

    if count > ((*(*variable).type_).element_count as UINT).wrapping_sub(offset) {
        WARN!(
            b"Offset %u, count %u overruns the variable (element count %u), fixing up.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            offset,
            count,
            (*(*variable).type_).element_count,
        );
        count = ((*(*variable).type_).element_count as UINT).wrapping_sub(offset);
    }

    if offset != 0 {
        src = src.offset(((*(*variable).type_).stride as UINT).wrapping_mul(offset) as isize);
    }

    i = 0 as UINT;
    while i < count {
        read_matrix_from_buffer(
            variable,
            src as *mut core::ffi::c_void,
            dst.offset(i as isize),
            transpose,
        );
        src = src.offset((*(*variable).type_).stride as isize);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn impl_from_ID3D10EffectMatrixVariable(iface: *mut ID3D10EffectMatrixVariable) -> *mut d3d10_effect_variable {
    (iface as ULONG_PTR).wrapping_sub(core::mem::offset_of!(d3d10_effect_variable, ID3D10EffectVariable_iface) as ULONG_PTR) as *mut d3d10_effect_variable
}

unsafe extern "system" fn d3d10_effect_matrix_variable_IsValid(iface: *mut ID3D10EffectMatrixVariable) -> BOOL {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectMatrixVariable(iface);

    (v != core::ptr::addr_of_mut!(null_matrix_variable)) as BOOL
}
unsafe extern "system" fn d3d10_effect_matrix_variable_GetType(iface: *mut ID3D10EffectMatrixVariable) -> *mut ID3D10EffectType {
    return d3d10_effect_variable_GetType(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_GetDesc(iface: *mut ID3D10EffectMatrixVariable, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    return d3d10_effect_variable_GetDesc(iface as *mut ID3D10EffectVariable, desc);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_GetAnnotationByIndex(
    iface: *mut ID3D10EffectMatrixVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_GetAnnotationByName(
    iface: *mut ID3D10EffectMatrixVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetAnnotationByName(iface as *mut ID3D10EffectVariable, name)
}
unsafe extern "system" fn d3d10_effect_matrix_variable_GetMemberByIndex(
    iface: *mut ID3D10EffectMatrixVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_GetMemberByName(
    iface: *mut ID3D10EffectMatrixVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberByName(iface as *mut ID3D10EffectVariable, name)
}
unsafe extern "system" fn d3d10_effect_matrix_variable_GetMemberBySemantic(
    iface: *mut ID3D10EffectMatrixVariable,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberBySemantic(iface as *mut ID3D10EffectVariable, semantic);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_GetElement(iface: *mut ID3D10EffectMatrixVariable, index: UINT) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetElement(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_GetParentConstantBuffer(
    iface: *mut ID3D10EffectMatrixVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_GetParentConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_AsScalar(
    iface: *mut ID3D10EffectMatrixVariable,
) -> *mut ID3D10EffectScalarVariable {
    return d3d10_effect_variable_AsScalar(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_AsVector(
    iface: *mut ID3D10EffectMatrixVariable,
) -> *mut ID3D10EffectVectorVariable {
    return d3d10_effect_variable_AsVector(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_AsMatrix(
    iface: *mut ID3D10EffectMatrixVariable,
) -> *mut ID3D10EffectMatrixVariable {
    return d3d10_effect_variable_AsMatrix(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_AsString(iface: *mut ID3D10EffectMatrixVariable) -> *mut ID3D10EffectStringVariable {
    return d3d10_effect_variable_AsString(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_AsShaderResource(
    iface: *mut ID3D10EffectMatrixVariable,
) -> *mut ID3D10EffectShaderResourceVariable {
    return d3d10_effect_variable_AsShaderResource(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_AsRenderTargetView(
    iface: *mut ID3D10EffectMatrixVariable,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    return d3d10_effect_variable_AsRenderTargetView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_AsDepthStencilView(
    iface: *mut ID3D10EffectMatrixVariable,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    return d3d10_effect_variable_AsDepthStencilView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_AsConstantBuffer(
    iface: *mut ID3D10EffectMatrixVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_AsConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_AsShader(iface: *mut ID3D10EffectMatrixVariable) -> *mut ID3D10EffectShaderVariable {
    return d3d10_effect_variable_AsShader(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_AsBlend(iface: *mut ID3D10EffectMatrixVariable) -> *mut ID3D10EffectBlendVariable {
    return d3d10_effect_variable_AsBlend(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_AsDepthStencil(iface: *mut ID3D10EffectMatrixVariable) -> *mut ID3D10EffectDepthStencilVariable {
    return d3d10_effect_variable_AsDepthStencil(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_AsRasterizer(
    iface: *mut ID3D10EffectMatrixVariable,
) -> *mut ID3D10EffectRasterizerVariable {
    return d3d10_effect_variable_AsRasterizer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_AsSampler(iface: *mut ID3D10EffectMatrixVariable) -> *mut ID3D10EffectSamplerVariable {
    return d3d10_effect_variable_AsSampler(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_matrix_variable_SetRawValue(iface: *mut ID3D10EffectMatrixVariable, data: *mut ::core::ffi::c_void, offset: UINT, count: UINT) -> HRESULT {
    d3d10_effect_variable_SetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count)
}
unsafe extern "system" fn d3d10_effect_matrix_variable_GetRawValue(
    iface: *mut ID3D10EffectMatrixVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    return d3d10_effect_variable_GetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}

unsafe extern "system" fn d3d10_effect_matrix_variable_SetMatrix(iface: *mut ID3D10EffectMatrixVariable, data: *mut f32) -> HRESULT {
    let var: *mut d3d10_effect_variable = impl_from_ID3D10EffectMatrixVariable(iface);

    write_matrix_variable_to_buffer(var, data as *mut ::core::ffi::c_void, (FALSE) as BOOL);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_matrix_variable_GetMatrix(iface: *mut ID3D10EffectMatrixVariable, data: *mut f32) -> HRESULT {
    let var: *mut d3d10_effect_variable = impl_from_ID3D10EffectMatrixVariable(iface);

    read_matrix_variable_from_buffer(var, data as *mut core::ffi::c_void, (FALSE) as BOOL);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_matrix_variable_SetMatrixArray(iface: *mut ID3D10EffectMatrixVariable, data: *mut ::core::ffi::c_float, offset: UINT, count: UINT) -> HRESULT {
    let var: *mut d3d10_effect_variable = impl_from_ID3D10EffectMatrixVariable(iface);

    write_matrix_variable_array_to_buffer(var, data as *mut ::core::ffi::c_void, offset as ::core::ffi::c_uint, count as ::core::ffi::c_uint, (FALSE) as BOOL);

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_matrix_variable_GetMatrixArray(iface: *mut ID3D10EffectMatrixVariable, data: *mut f32, offset: UINT, count: UINT) -> HRESULT {
    let var: *mut d3d10_effect_variable = impl_from_ID3D10EffectMatrixVariable(iface);

    read_matrix_variable_array_from_buffer(var, data as *mut core::ffi::c_void, offset, count, (FALSE) as BOOL);

    S_OK
}

unsafe extern "system" fn d3d10_effect_matrix_variable_SetMatrixTranspose(iface: *mut ID3D10EffectMatrixVariable, data: *mut f32) -> HRESULT {
    let var: *mut d3d10_effect_variable = impl_from_ID3D10EffectMatrixVariable(iface);
    write_matrix_variable_to_buffer(var, data as *mut ::core::ffi::c_void, (TRUE) as BOOL);
    return S_OK;
}

unsafe extern "system" fn d3d10_effect_matrix_variable_GetMatrixTranspose(iface: *mut ID3D10EffectMatrixVariable, data: *mut f32) -> HRESULT {
    let var: *mut d3d10_effect_variable = impl_from_ID3D10EffectMatrixVariable(iface);
    read_matrix_variable_from_buffer(var, data as *mut core::ffi::c_void, (TRUE) as BOOL);
    S_OK
}

unsafe extern "system" fn d3d10_effect_matrix_variable_SetMatrixTransposeArray(iface: *mut ID3D10EffectMatrixVariable, data: *mut ::core::ffi::c_float, offset: UINT, count: UINT) -> HRESULT {
    let var = impl_from_ID3D10EffectMatrixVariable(iface);
    write_matrix_variable_array_to_buffer(var, data as *mut ::core::ffi::c_void, offset, count, (TRUE) as BOOL);
    S_OK
}

unsafe extern "system" fn d3d10_effect_matrix_variable_GetMatrixTransposeArray(iface: *mut ID3D10EffectMatrixVariable, data: *mut f32, offset: UINT, count: UINT) -> HRESULT {
    let var = impl_from_ID3D10EffectMatrixVariable(iface);
    read_matrix_variable_array_from_buffer(var, data as *mut core::ffi::c_void, offset, count, (TRUE) as BOOL);
    return S_OK;
}
unsafe extern "C" fn impl_from_ID3D10EffectStringVariable(iface: *mut ID3D10EffectStringVariable) -> *mut d3d10_effect_variable {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d10_effect_variable, ID3D10EffectVariable_iface)) as *mut d3d10_effect_variable
}
unsafe extern "system" fn d3d10_effect_string_variable_IsValid(iface: *mut ID3D10EffectStringVariable) -> BOOL {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectStringVariable(iface);

    return (v != core::ptr::addr_of_mut!(null_string_variable)) as BOOL;
}
unsafe extern "system" fn d3d10_effect_string_variable_GetType(iface: *mut ID3D10EffectStringVariable) -> *mut ID3D10EffectType {
    return d3d10_effect_variable_GetType(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_GetDesc(iface: *mut ID3D10EffectStringVariable, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    return d3d10_effect_variable_GetDesc(iface as *mut ID3D10EffectVariable, desc);
}
unsafe extern "system" fn d3d10_effect_string_variable_GetAnnotationByIndex(
    iface: *mut ID3D10EffectStringVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_string_variable_GetAnnotationByName(
    iface: *mut ID3D10EffectStringVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByName(iface as *mut ID3D10EffectVariable, name);
}
unsafe extern "system" fn d3d10_effect_string_variable_GetMemberByIndex(
    iface: *mut ID3D10EffectStringVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_string_variable_GetMemberByName(
    iface: *mut ID3D10EffectStringVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberByName(iface as *mut ID3D10EffectVariable, name)
}
unsafe extern "system" fn d3d10_effect_string_variable_GetMemberBySemantic(
    iface: *mut ID3D10EffectStringVariable,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberBySemantic(iface as *mut ID3D10EffectVariable, semantic)
}
unsafe extern "system" fn d3d10_effect_string_variable_GetElement(iface: *mut ID3D10EffectStringVariable, index: UINT) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetElement(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_string_variable_GetParentConstantBuffer(
    iface: *mut ID3D10EffectStringVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_GetParentConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_AsScalar(
    iface: *mut ID3D10EffectStringVariable,
) -> *mut ID3D10EffectScalarVariable {
    return d3d10_effect_variable_AsScalar(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_AsVector(
    iface: *mut ID3D10EffectStringVariable,
) -> *mut ID3D10EffectVectorVariable {
    return d3d10_effect_variable_AsVector(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_AsMatrix(
    iface: *mut ID3D10EffectStringVariable,
) -> *mut ID3D10EffectMatrixVariable {
    return d3d10_effect_variable_AsMatrix(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_AsString(iface: *mut ID3D10EffectStringVariable) -> *mut ID3D10EffectStringVariable {
    d3d10_effect_variable_AsString(iface as *mut ID3D10EffectVariable)
}
unsafe extern "system" fn d3d10_effect_string_variable_AsShaderResource(
    iface: *mut ID3D10EffectStringVariable,
) -> *mut ID3D10EffectShaderResourceVariable {
    return d3d10_effect_variable_AsShaderResource(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_AsRenderTargetView(
    iface: *mut ID3D10EffectStringVariable,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    return d3d10_effect_variable_AsRenderTargetView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_AsDepthStencilView(
    iface: *mut ID3D10EffectStringVariable,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    return d3d10_effect_variable_AsDepthStencilView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_AsConstantBuffer(
    iface: *mut ID3D10EffectStringVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_AsConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_AsShader(iface: *mut ID3D10EffectStringVariable) -> *mut ID3D10EffectShaderVariable {
    return d3d10_effect_variable_AsShader(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_AsBlend(iface: *mut ID3D10EffectStringVariable) -> *mut ID3D10EffectBlendVariable {
    return d3d10_effect_variable_AsBlend(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_AsDepthStencil(iface: *mut ID3D10EffectStringVariable) -> *mut ID3D10EffectDepthStencilVariable {
    return d3d10_effect_variable_AsDepthStencil(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_AsRasterizer(
    iface: *mut ID3D10EffectStringVariable,
) -> *mut ID3D10EffectRasterizerVariable {
    return d3d10_effect_variable_AsRasterizer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_AsSampler(
    iface: *mut ID3D10EffectStringVariable,
) -> *mut ID3D10EffectSamplerVariable {
    return d3d10_effect_variable_AsSampler(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_string_variable_SetRawValue(iface: *mut ID3D10EffectStringVariable, data: *mut ::core::ffi::c_void, offset: UINT, count: UINT) -> HRESULT {
    return d3d10_effect_variable_SetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}

unsafe extern "system" fn d3d10_effect_string_variable_GetRawValue(
    iface: *mut ID3D10EffectStringVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    return d3d10_effect_variable_GetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}

unsafe extern "system" fn d3d10_effect_string_variable_GetString(iface: *mut ID3D10EffectStringVariable, str: *mut *const core::ffi::c_char) -> HRESULT {
    let var: *mut d3d10_effect_variable = impl_from_ID3D10EffectStringVariable(iface);
    let value: *mut core::ffi::c_char = (*var).u.buffer.local_buffer as *mut core::ffi::c_char;

    if value.is_null() {
        return E_FAIL;
    }

    if str.is_null() {
        return E_INVALIDARG;
    }

    *str = value;

    S_OK
}
unsafe extern "system" fn d3d10_effect_string_variable_GetStringArray(
    iface: *mut ID3D10EffectStringVariable,
    strs: *mut *const i8,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    // FIXME("iface %p, strs %p, offset %u, count %u stub!\n", iface, strs, offset, count);
    E_NOTIMPL
}
unsafe extern "C" fn set_shader_resource_variable(src: *mut *mut ID3D10ShaderResourceView, dst: *mut *mut ID3D10ShaderResourceView) {
    if *dst == *src {
        return;
    }
    if !(*src).is_null() {
        ID3D10ShaderResourceView_AddRef(*src);
    }
    if !(*dst).is_null() {
        ID3D10ShaderResourceView_Release(*dst);
    }
    *dst = *src;
}
unsafe extern "C" fn impl_from_ID3D10EffectShaderResourceVariable(
    iface: *mut ID3D10EffectShaderResourceVariable,
) -> *mut d3d10_effect_variable {
    (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(d3d10_effect_variable, ID3D10EffectVariable_iface)
            as ULONG_PTR,
    ) as *mut d3d10_effect_variable
}

unsafe extern "system" fn d3d10_effect_shader_resource_variable_IsValid(iface: *mut ID3D10EffectShaderResourceVariable) -> BOOL {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectShaderResourceVariable(iface);

    (v != core::ptr::addr_of_mut!(null_shader_resource_variable)) as BOOL
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_GetType(iface: *mut ID3D10EffectShaderResourceVariable) -> *mut ID3D10EffectType {
    return d3d10_effect_variable_GetType(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_GetDesc(iface: *mut ID3D10EffectShaderResourceVariable, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    return d3d10_effect_variable_GetDesc(iface as *mut ID3D10EffectVariable, desc);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_GetAnnotationByIndex(
    iface: *mut ID3D10EffectShaderResourceVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_GetAnnotationByName(
    iface: *mut ID3D10EffectShaderResourceVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByName(iface as *mut ID3D10EffectVariable, name);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_GetMemberByIndex(
    iface: *mut ID3D10EffectShaderResourceVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberByIndex(iface as *mut ID3D10EffectVariable, index)
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_GetMemberByName(
    iface: *mut ID3D10EffectShaderResourceVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberByName(iface as *mut ID3D10EffectVariable, name)
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_GetMemberBySemantic(
    iface: *mut ID3D10EffectShaderResourceVariable,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberBySemantic(iface as *mut ID3D10EffectVariable, semantic)
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_GetElement(iface: *mut ID3D10EffectShaderResourceVariable, index: UINT) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetElement(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_GetParentConstantBuffer(
    iface: *mut ID3D10EffectShaderResourceVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_GetParentConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_AsScalar(
    iface: *mut ID3D10EffectShaderResourceVariable,
) -> *mut ID3D10EffectScalarVariable {
    return d3d10_effect_variable_AsScalar(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_AsVector(
    iface: *mut ID3D10EffectShaderResourceVariable,
) -> *mut ID3D10EffectVectorVariable {
    return d3d10_effect_variable_AsVector(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_AsMatrix(
    iface: *mut ID3D10EffectShaderResourceVariable,
) -> *mut ID3D10EffectMatrixVariable {
    return d3d10_effect_variable_AsMatrix(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_AsString(
    iface: *mut ID3D10EffectShaderResourceVariable,
) -> *mut ID3D10EffectStringVariable {
    return d3d10_effect_variable_AsString(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_AsShaderResource(
    iface: *mut ID3D10EffectShaderResourceVariable,
) -> *mut ID3D10EffectShaderResourceVariable {
    return d3d10_effect_variable_AsShaderResource(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_AsRenderTargetView(
    iface: *mut ID3D10EffectShaderResourceVariable,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    return d3d10_effect_variable_AsRenderTargetView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_AsDepthStencilView(
    iface: *mut ID3D10EffectShaderResourceVariable,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    return d3d10_effect_variable_AsDepthStencilView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_AsConstantBuffer(
    iface: *mut ID3D10EffectShaderResourceVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_AsConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_AsShader(iface: *mut ID3D10EffectShaderResourceVariable) -> *mut ID3D10EffectShaderVariable {
    return d3d10_effect_variable_AsShader(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_AsBlend(iface: *mut ID3D10EffectShaderResourceVariable) -> *mut ID3D10EffectBlendVariable {
    return d3d10_effect_variable_AsBlend(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_AsDepthStencil(iface: *mut ID3D10EffectShaderResourceVariable) -> *mut ID3D10EffectDepthStencilVariable {
    return d3d10_effect_variable_AsDepthStencil(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_AsRasterizer(
    iface: *mut ID3D10EffectShaderResourceVariable,
) -> *mut ID3D10EffectRasterizerVariable {
    return d3d10_effect_variable_AsRasterizer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_AsSampler(
    iface: *mut ID3D10EffectShaderResourceVariable,
) -> *mut ID3D10EffectSamplerVariable {
    return d3d10_effect_variable_AsSampler(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_SetRawValue(
    iface: *mut ID3D10EffectShaderResourceVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    d3d10_effect_variable_SetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count)
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_GetRawValue(
    iface: *mut ID3D10EffectShaderResourceVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    return d3d10_effect_variable_GetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}

unsafe extern "system" fn d3d10_effect_shader_resource_variable_SetResource(
    iface: *mut ID3D10EffectShaderResourceVariable,
    mut resource: *mut ID3D10ShaderResourceView,
) -> HRESULT {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectShaderResourceVariable(iface);
    if d3d10_effect_shader_resource_variable_IsValid(iface) == 0 {
        return E_FAIL;
    }
    set_shader_resource_variable(&raw mut resource, (*v).u.resource.srv);
    return S_OK;
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_GetResource(
    iface: *mut ID3D10EffectShaderResourceVariable,
    resource: *mut *mut ID3D10ShaderResourceView,
) -> HRESULT {
    // FIXME("iface %p, resource %p stub!\n", iface, resource);
    E_NOTIMPL
}

unsafe extern "system" fn d3d10_effect_shader_resource_variable_SetResourceArray(
    iface: *mut ID3D10EffectShaderResourceVariable,
    resources: *mut *mut ID3D10ShaderResourceView,
    offset: UINT,
    mut count: UINT,
) -> HRESULT {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectShaderResourceVariable(iface);
    let mut rsrc_view: *mut *mut ID3D10ShaderResourceView;
    let mut i: UINT;

    if (*(*v).type_).element_count == 0 {
        return d3d10_effect_shader_resource_variable_SetResource(iface, *resources);
    }

    if offset >= (*(*v).type_).element_count as UINT {
        WARN!(
            b"Offset %u larger than element count %u, ignoring.\n\0".as_ptr() as PCHAR,
            offset,
            (*(*v).type_).element_count as UINT,
        );
        return S_OK;
    }

    if count > ((*(*v).type_).element_count as UINT).wrapping_sub(offset) {
        WARN!(
            b"Offset %u, count %u overruns the variable (element count %u), fixing up.\n\0".as_ptr() as PCHAR,
            offset,
            count,
            (*(*v).type_).element_count as UINT,
        );
        count = ((*(*v).type_).element_count as UINT).wrapping_sub(offset);
    }

    rsrc_view = (*v).u.resource.srv.offset(offset as isize);
    i = 0;
    while i < count {
        set_shader_resource_variable(
            resources.offset(i as isize),
            rsrc_view.offset(i as isize),
        );
        i = i.wrapping_add(1);
    }

    return S_OK;
}
unsafe extern "system" fn d3d10_effect_shader_resource_variable_GetResourceArray(
    iface: *mut ID3D10EffectShaderResourceVariable,
    resources: *mut *mut ID3D10ShaderResourceView,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    // FIXME("iface %p, resources %p, offset %u, count %u stub!\n", iface, resources, offset, count);
    E_NOTIMPL
}
unsafe extern "C" fn impl_from_ID3D10EffectRenderTargetViewVariable(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
) -> *mut d3d10_effect_variable {
    (iface as usize).wrapping_sub(core::mem::offset_of!(d3d10_effect_variable, ID3D10EffectVariable_iface))
        as *mut d3d10_effect_variable
}

unsafe extern "system" fn d3d10_effect_render_target_view_variable_IsValid(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
) -> BOOL {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectRenderTargetViewVariable(iface);

    (v != core::ptr::addr_of_mut!(null_render_target_view_variable)) as BOOL
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_GetType(iface: *mut ID3D10EffectRenderTargetViewVariable) -> *mut ID3D10EffectType {
    return d3d10_effect_variable_GetType(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_GetDesc(iface: *mut ID3D10EffectRenderTargetViewVariable, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    return d3d10_effect_variable_GetDesc(iface as *mut ID3D10EffectVariable, desc);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_GetAnnotationByIndex(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_GetAnnotationByName(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetAnnotationByName(iface as *mut ID3D10EffectVariable, name)
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_GetMemberByIndex(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_GetMemberByName(iface: *mut ID3D10EffectRenderTargetViewVariable, name: *const core::ffi::c_char) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberByName(iface as *mut ID3D10EffectVariable, name)
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_GetMemberBySemantic(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberBySemantic(iface as *mut ID3D10EffectVariable, semantic);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_GetElement(iface: *mut ID3D10EffectRenderTargetViewVariable, index: UINT) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetElement(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_GetParentConstantBuffer(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_GetParentConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_AsScalar(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
) -> *mut ID3D10EffectScalarVariable {
    return d3d10_effect_variable_AsScalar(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_AsVector(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
) -> *mut ID3D10EffectVectorVariable {
    return d3d10_effect_variable_AsVector(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_AsMatrix(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
) -> *mut ID3D10EffectMatrixVariable {
    return d3d10_effect_variable_AsMatrix(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_AsString(iface: *mut ID3D10EffectRenderTargetViewVariable) -> *mut ID3D10EffectStringVariable {
    return d3d10_effect_variable_AsString(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_AsShaderResource(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
) -> *mut ID3D10EffectShaderResourceVariable {
    return d3d10_effect_variable_AsShaderResource(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_AsRenderTargetView(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    return d3d10_effect_variable_AsRenderTargetView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_AsDepthStencilView(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    return d3d10_effect_variable_AsDepthStencilView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_AsConstantBuffer(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_AsConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_AsShader(iface: *mut ID3D10EffectRenderTargetViewVariable) -> *mut ID3D10EffectShaderVariable {
    return d3d10_effect_variable_AsShader(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_AsBlend(iface: *mut ID3D10EffectRenderTargetViewVariable) -> *mut ID3D10EffectBlendVariable {
    return d3d10_effect_variable_AsBlend(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_AsDepthStencil(iface: *mut ID3D10EffectRenderTargetViewVariable) -> *mut ID3D10EffectDepthStencilVariable {
    return d3d10_effect_variable_AsDepthStencil(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_AsRasterizer(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
) -> *mut ID3D10EffectRasterizerVariable {
    return d3d10_effect_variable_AsRasterizer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_AsSampler(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
) -> *mut ID3D10EffectSamplerVariable {
    return d3d10_effect_variable_AsSampler(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_SetRawValue(iface: *mut ID3D10EffectRenderTargetViewVariable, data: *mut ::core::ffi::c_void, offset: UINT, count: UINT) -> HRESULT {
    d3d10_effect_variable_SetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count)
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_GetRawValue(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    d3d10_effect_variable_GetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count)
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_SetRenderTarget(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
    view: *mut ID3D10RenderTargetView,
) -> HRESULT {
    // FIXME("iface %p, view %p stub!\n", iface, view);
    E_NOTIMPL
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_GetRenderTarget(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
    view: *mut *mut ID3D10RenderTargetView,
) -> HRESULT {
    // FIXME("iface %p, view %p stub!\n", iface, view);
    E_NOTIMPL
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_SetRenderTargetArray(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
    views: *mut *mut ID3D10RenderTargetView,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    // FIXME("iface %p, views %p, offset %u, count %u stub!\n", iface, views, offset, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3d10_effect_render_target_view_variable_GetRenderTargetArray(
    iface: *mut ID3D10EffectRenderTargetViewVariable,
    views: *mut *mut ID3D10RenderTargetView,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    // FIXME("iface %p, views %p, offset %u, count %u stub!\n", iface, views, offset, count);
    E_NOTIMPL
}
unsafe extern "C" fn impl_from_ID3D10EffectDepthStencilViewVariable(iface: *mut ID3D10EffectDepthStencilViewVariable) -> *mut d3d10_effect_variable {
    (iface as *mut u8).sub(core::mem::offset_of!(d3d10_effect_variable, ID3D10EffectVariable_iface)) as *mut d3d10_effect_variable
}

unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_IsValid(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
) -> BOOL {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectDepthStencilViewVariable(iface);

    (v != core::ptr::addr_of_mut!(null_depth_stencil_view_variable)) as BOOL
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_GetType(iface: *mut ID3D10EffectDepthStencilViewVariable) -> *mut ID3D10EffectType {
    return d3d10_effect_variable_GetType(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_GetDesc(iface: *mut ID3D10EffectDepthStencilViewVariable, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    return d3d10_effect_variable_GetDesc(iface as *mut ID3D10EffectVariable, desc);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_GetAnnotationByIndex(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_GetAnnotationByName(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByName(iface as *mut ID3D10EffectVariable, name);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_GetMemberByIndex(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_GetMemberByName(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberByName(iface as *mut ID3D10EffectVariable, name)
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_GetMemberBySemantic(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberBySemantic(iface as *mut ID3D10EffectVariable, semantic);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_GetElement(iface: *mut ID3D10EffectDepthStencilViewVariable, index: UINT) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetElement(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_GetParentConstantBuffer(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_GetParentConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_AsScalar(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
) -> *mut ID3D10EffectScalarVariable {
    return d3d10_effect_variable_AsScalar(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_AsVector(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
) -> *mut ID3D10EffectVectorVariable {
    return d3d10_effect_variable_AsVector(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_AsMatrix(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
) -> *mut ID3D10EffectMatrixVariable {
    return d3d10_effect_variable_AsMatrix(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_AsString(iface: *mut ID3D10EffectDepthStencilViewVariable) -> *mut ID3D10EffectStringVariable {
    return d3d10_effect_variable_AsString(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_AsShaderResource(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
) -> *mut ID3D10EffectShaderResourceVariable {
    return d3d10_effect_variable_AsShaderResource(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_AsRenderTargetView(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    return d3d10_effect_variable_AsRenderTargetView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_AsDepthStencilView(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    return d3d10_effect_variable_AsDepthStencilView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_AsConstantBuffer(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_AsConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_AsShader(iface: *mut ID3D10EffectDepthStencilViewVariable) -> *mut ID3D10EffectShaderVariable {
    return d3d10_effect_variable_AsShader(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_AsBlend(iface: *mut ID3D10EffectDepthStencilViewVariable) -> *mut ID3D10EffectBlendVariable {
    return d3d10_effect_variable_AsBlend(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_AsDepthStencil(iface: *mut ID3D10EffectDepthStencilViewVariable) -> *mut ID3D10EffectDepthStencilVariable {
    return d3d10_effect_variable_AsDepthStencil(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_AsRasterizer(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
) -> *mut ID3D10EffectRasterizerVariable {
    return d3d10_effect_variable_AsRasterizer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_AsSampler(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
) -> *mut ID3D10EffectSamplerVariable {
    return d3d10_effect_variable_AsSampler(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_SetRawValue(iface: *mut ID3D10EffectDepthStencilViewVariable, data: *mut ::core::ffi::c_void, offset: UINT, count: UINT) -> HRESULT {
    return d3d10_effect_variable_SetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_GetRawValue(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    return d3d10_effect_variable_GetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_SetDepthStencil(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
    view: *mut ID3D10DepthStencilView,
) -> HRESULT {
    // FIXME("iface %p, view %p stub!\n", iface, view);
    E_NOTIMPL
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_GetDepthStencil(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
    view: *mut *mut ID3D10DepthStencilView,
) -> HRESULT {
    // FIXME("iface %p, view %p stub!\n", iface, view);
    E_NOTIMPL
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_SetDepthStencilArray(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
    views: *mut *mut ID3D10DepthStencilView,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    // FIXME("iface %p, views %p, offset %u, count %u stub!\n", iface, views, offset, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3d10_effect_depth_stencil_view_variable_GetDepthStencilArray(
    iface: *mut ID3D10EffectDepthStencilViewVariable,
    views: *mut *mut ID3D10DepthStencilView,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    // FIXME("iface %p, views %p, offset %u, count %u stub!\n", iface, views, offset, count);
    E_NOTIMPL
}
unsafe extern "system" fn d3d10_effect_shader_variable_IsValid(iface: *mut ID3D10EffectShaderVariable) -> BOOL {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectShaderVariable(iface);

    (v != core::ptr::addr_of_mut!(null_shader_variable)) as BOOL
}
unsafe extern "system" fn d3d10_effect_shader_variable_GetType(iface: *mut ID3D10EffectShaderVariable) -> *mut ID3D10EffectType {
    return d3d10_effect_variable_GetType(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_GetDesc(iface: *mut ID3D10EffectShaderVariable, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    return d3d10_effect_variable_GetDesc(iface as *mut ID3D10EffectVariable, desc);
}
unsafe extern "system" fn d3d10_effect_shader_variable_GetAnnotationByIndex(
    iface: *mut ID3D10EffectShaderVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_shader_variable_GetAnnotationByName(
    iface: *mut ID3D10EffectShaderVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByName(iface as *mut ID3D10EffectVariable, name);
}
unsafe extern "system" fn d3d10_effect_shader_variable_GetMemberByIndex(
    iface: *mut ID3D10EffectShaderVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_shader_variable_GetMemberByName(
    iface: *mut ID3D10EffectShaderVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberByName(iface as *mut ID3D10EffectVariable, name)
}
unsafe extern "system" fn d3d10_effect_shader_variable_GetMemberBySemantic(
    iface: *mut ID3D10EffectShaderVariable,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberBySemantic(iface as *mut ID3D10EffectVariable, semantic)
}
unsafe extern "system" fn d3d10_effect_shader_variable_GetElement(iface: *mut ID3D10EffectShaderVariable, index: UINT) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetElement(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_shader_variable_GetParentConstantBuffer(
    iface: *mut ID3D10EffectShaderVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_GetParentConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_AsScalar(
    iface: *mut ID3D10EffectShaderVariable,
) -> *mut ID3D10EffectScalarVariable {
    return d3d10_effect_variable_AsScalar(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_AsVector(
    iface: *mut ID3D10EffectShaderVariable,
) -> *mut ID3D10EffectVectorVariable {
    return d3d10_effect_variable_AsVector(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_AsMatrix(
    iface: *mut ID3D10EffectShaderVariable,
) -> *mut ID3D10EffectMatrixVariable {
    return d3d10_effect_variable_AsMatrix(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_AsString(iface: *mut ID3D10EffectShaderVariable) -> *mut ID3D10EffectStringVariable {
    return d3d10_effect_variable_AsString(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_AsShaderResource(
    iface: *mut ID3D10EffectShaderVariable,
) -> *mut ID3D10EffectShaderResourceVariable {
    return d3d10_effect_variable_AsShaderResource(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_AsRenderTargetView(
    iface: *mut ID3D10EffectShaderVariable,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    return d3d10_effect_variable_AsRenderTargetView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_AsDepthStencilView(
    iface: *mut ID3D10EffectShaderVariable,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    return d3d10_effect_variable_AsDepthStencilView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_AsConstantBuffer(
    iface: *mut ID3D10EffectShaderVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_AsConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_AsShader(iface: *mut ID3D10EffectShaderVariable) -> *mut ID3D10EffectShaderVariable {
    return d3d10_effect_variable_AsShader(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_AsBlend(iface: *mut ID3D10EffectShaderVariable) -> *mut ID3D10EffectBlendVariable {
    d3d10_effect_variable_AsBlend(iface as *mut ID3D10EffectVariable)
}
unsafe extern "system" fn d3d10_effect_shader_variable_AsDepthStencil(iface: *mut ID3D10EffectShaderVariable) -> *mut ID3D10EffectDepthStencilVariable {
    return d3d10_effect_variable_AsDepthStencil(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_AsRasterizer(iface: *mut ID3D10EffectShaderVariable) -> *mut ID3D10EffectRasterizerVariable {
    return d3d10_effect_variable_AsRasterizer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_AsSampler(
    iface: *mut ID3D10EffectShaderVariable,
) -> *mut ID3D10EffectSamplerVariable {
    return d3d10_effect_variable_AsSampler(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_shader_variable_SetRawValue(iface: *mut ID3D10EffectShaderVariable, data: *mut ::core::ffi::c_void, offset: UINT, count: UINT) -> HRESULT {
    d3d10_effect_variable_SetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count)
}

unsafe extern "system" fn d3d10_effect_shader_variable_GetRawValue(
    iface: *mut ID3D10EffectShaderVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    return d3d10_effect_variable_GetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}
unsafe extern "C" fn d3d10_get_shader_variable(mut v: *mut d3d10_effect_variable, shader_index: UINT, s: *mut *mut d3d10_effect_shader_variable, basetype: *mut D3D10_SHADER_VARIABLE_TYPE) -> HRESULT {
    let mut i: core::ffi::c_uint = 0;

    v = d3d10_array_get_element(v, 0);

    if shader_index == 0 {
        *s = core::ptr::addr_of_mut!((*v).u.shader);
        if !basetype.is_null() {
            *basetype = (*(*v).type_).basetype;
        }
        return S_OK;
    }

    while i < (*(*v).effect).shaders.count {
        if v == *(*(*v).effect).shaders.v.add(i as usize) {
            break;
        }
        i = i.wrapping_add(1);
    }

    if (i as UINT).wrapping_add(shader_index) >= (*(*v).effect).shaders.count {
        WARN!(b"Invalid shader index %u.\n\0".as_ptr() as *const core::ffi::c_char, shader_index);
        return E_FAIL;
    }

    *s = core::ptr::addr_of_mut!((**(*(*v).effect).shaders.v.add((i as UINT).wrapping_add(shader_index) as usize)).u.shader);
    if !basetype.is_null() {
        *basetype = (*(**(*(*v).effect).shaders.v.add((i as UINT).wrapping_add(shader_index) as usize)).type_).basetype;
    }

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_shader_variable_GetShaderDesc(
    iface: *mut ID3D10EffectShaderVariable,
    index: UINT,
    desc: *mut D3D10_EFFECT_SHADER_DESC,
) -> HRESULT {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectShaderVariable(iface);
    let mut s: *mut d3d10_effect_shader_variable = core::ptr::null_mut();
    let mut shader_desc: D3D10_SHADER_DESC = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = d3d10_get_shader_variable(v, index, &raw mut s, core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }

    memset(desc as *mut core::ffi::c_void, 0, core::mem::size_of::<D3D10_EFFECT_SHADER_DESC>());
    if !(*s).input_signature.is_null() {
        (*desc).pInputSignature = ID3D10Blob_GetBufferPointer((*s).input_signature) as *const BYTE;
    }
    (*desc).SODecl = (*s).stream_output_declaration;
    (*desc).IsInline = (*s).isinline() as BOOL;
    if !(*s).bytecode.is_null() {
        (*desc).pBytecode = ID3D10Blob_GetBufferPointer((*s).bytecode) as *const BYTE;
        (*desc).BytecodeLength = ID3D10Blob_GetBufferSize((*s).bytecode) as UINT;
    }
    if !(*s).reflection.is_null() {
        hr = (*(*(*s).reflection).lpVtbl)
            .GetDesc
            .unwrap_unchecked()((*s).reflection, &raw mut shader_desc);
        if hr >= 0 {
            (*desc).NumInputSignatureEntries = shader_desc.InputParameters;
            (*desc).NumOutputSignatureEntries = shader_desc.OutputParameters;
        }
    }

    hr
}

unsafe extern "system" fn d3d10_effect_shader_variable_GetVertexShader(
    iface: *mut ID3D10EffectShaderVariable,
    index: UINT,
    shader: *mut *mut ID3D10VertexShader,
) -> HRESULT {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectShaderVariable(iface);
    let mut s: *mut d3d10_effect_shader_variable = core::ptr::null_mut();
    let mut basetype: D3D10_SHADER_VARIABLE_TYPE = D3D_SVT_VOID;
    let mut hr: HRESULT;

    *shader = core::ptr::null_mut();

    hr = d3d10_get_shader_variable(v, index, &raw mut s, &raw mut basetype);
    if hr < 0 {
        return hr;
    }

    if basetype != D3D10_SVT_VERTEXSHADER {
        WARN!(b"Shader is not a vertex shader.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    *shader = (*s).shader.vs;
    if !(*shader).is_null() {
        ID3D10VertexShader_AddRef(*shader);
    }

    S_OK
}
unsafe extern "system" fn d3d10_effect_shader_variable_GetGeometryShader(iface: *mut ID3D10EffectShaderVariable, index: UINT, shader: *mut *mut ID3D10GeometryShader) -> HRESULT {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectShaderVariable(iface);
    let mut s: *mut d3d10_effect_shader_variable = core::ptr::null_mut();
    let mut basetype: D3D10_SHADER_VARIABLE_TYPE = core::mem::zeroed();
    let mut hr: HRESULT;

    *shader = core::ptr::null_mut();

    hr = d3d10_get_shader_variable(v, index, &mut s, &mut basetype);
    if hr < 0 {
        return hr;
    }

    if basetype != D3D10_SVT_GEOMETRYSHADER {
        WARN!("Shader is not a geometry shader.\n");
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    *shader = (*s).shader.gs;
    if !(*shader).is_null() {
        ID3D10GeometryShader_AddRef(*shader);
    }

    return S_OK;
}
unsafe extern "system" fn d3d10_effect_shader_variable_GetPixelShader(iface: *mut ID3D10EffectShaderVariable, index: UINT, shader: *mut *mut ID3D10PixelShader) -> HRESULT {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectShaderVariable(iface);
    let mut s: *mut d3d10_effect_shader_variable = core::ptr::null_mut();
    let mut basetype: D3D10_SHADER_VARIABLE_TYPE = core::mem::zeroed();
    let mut hr: HRESULT;

    *shader = core::ptr::null_mut();

    hr = d3d10_get_shader_variable(v, index, &mut s, &mut basetype);
    if hr < 0 {
        return hr;
    }

    if basetype != D3D10_SVT_PIXELSHADER {
        WARN!(b"Shader is not a pixel shader.\n\0".as_ptr() as PCHAR);
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    *shader = (*s).shader.ps;
    if !(*shader).is_null() {
        ID3D10PixelShader_AddRef(*shader);
    }

    return S_OK;
}
unsafe extern "C" fn d3d10_get_shader_variable_signature(v: *mut d3d10_effect_variable, shader_index: UINT, element_index: UINT, output: BOOL, desc: *mut D3D10_SIGNATURE_PARAMETER_DESC) -> HRESULT {
    let mut s: *mut d3d10_effect_shader_variable = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = d3d10_get_shader_variable(v, shader_index, core::ptr::addr_of_mut!(s), core::ptr::null_mut());
    if hr < 0 {
        return hr;
    }

    if (*s).reflection.is_null() {
        return (D3DERR_INVALIDCALL) as HRESULT;
    }

    if output != 0 {
        return (*(*(*s).reflection).lpVtbl)
            .GetOutputParameterDesc
            .unwrap_unchecked()((*s).reflection, element_index, desc);
    } else {
        return (*(*(*s).reflection).lpVtbl)
            .GetInputParameterDesc
            .unwrap_unchecked()((*s).reflection, element_index, desc);
    }
}

unsafe extern "system" fn d3d10_effect_shader_variable_GetInputSignatureElementDesc(
    iface: *mut ID3D10EffectShaderVariable,
    shader_index: UINT,
    element_index: UINT,
    desc: *mut D3D10_SIGNATURE_PARAMETER_DESC,
) -> HRESULT {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectShaderVariable(iface);

    if (*(*iface).lpVtbl).IsValid.unwrap_unchecked()(iface) == 0 {
        WARN!(b"Null variable specified\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    return d3d10_get_shader_variable_signature(v, shader_index, element_index, (FALSE) as BOOL, desc);
}

unsafe extern "system" fn d3d10_effect_shader_variable_GetOutputSignatureElementDesc(
    iface: *mut ID3D10EffectShaderVariable,
    shader_index: UINT,
    element_index: UINT,
    desc: *mut D3D10_SIGNATURE_PARAMETER_DESC,
) -> HRESULT {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectShaderVariable(iface);
    if (*(*iface).lpVtbl).IsValid.unwrap_unchecked()(iface) == 0 {
        WARN!(b"Null variable specified\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }
    return d3d10_get_shader_variable_signature(v, shader_index, element_index, (TRUE) as BOOL, desc);
}
unsafe extern "C" fn impl_from_ID3D10EffectBlendVariable(
    iface: *mut ID3D10EffectBlendVariable,
) -> *mut d3d10_effect_variable {
    CONTAINING_RECORD!(iface, d3d10_effect_variable, ID3D10EffectVariable_iface)
}

unsafe extern "system" fn d3d10_effect_blend_variable_IsValid(iface: *mut ID3D10EffectBlendVariable) -> BOOL {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectBlendVariable(iface);

    return (v != core::ptr::addr_of_mut!(null_blend_variable)) as BOOL;
}
unsafe extern "system" fn d3d10_effect_blend_variable_GetType(iface: *mut ID3D10EffectBlendVariable) -> *mut ID3D10EffectType {
    return d3d10_effect_variable_GetType(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_GetDesc(iface: *mut ID3D10EffectBlendVariable, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    return d3d10_effect_variable_GetDesc(iface as *mut ID3D10EffectVariable, desc);
}
unsafe extern "system" fn d3d10_effect_blend_variable_GetAnnotationByIndex(
    iface: *mut ID3D10EffectBlendVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_blend_variable_GetAnnotationByName(
    iface: *mut ID3D10EffectBlendVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByName(iface as *mut ID3D10EffectVariable, name);
}
unsafe extern "system" fn d3d10_effect_blend_variable_GetMemberByIndex(
    iface: *mut ID3D10EffectBlendVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_blend_variable_GetMemberByName(
    iface: *mut ID3D10EffectBlendVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByName(iface as *mut ID3D10EffectVariable, name);
}
unsafe extern "system" fn d3d10_effect_blend_variable_GetMemberBySemantic(
    iface: *mut ID3D10EffectBlendVariable,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberBySemantic(iface as *mut ID3D10EffectVariable, semantic)
}
unsafe extern "system" fn d3d10_effect_blend_variable_GetElement(iface: *mut ID3D10EffectBlendVariable, index: UINT) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetElement(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_blend_variable_GetParentConstantBuffer(
    iface: *mut ID3D10EffectBlendVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_GetParentConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_AsScalar(
    iface: *mut ID3D10EffectBlendVariable,
) -> *mut ID3D10EffectScalarVariable {
    return d3d10_effect_variable_AsScalar(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_AsVector(
    iface: *mut ID3D10EffectBlendVariable,
) -> *mut ID3D10EffectVectorVariable {
    return d3d10_effect_variable_AsVector(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_AsMatrix(iface: *mut ID3D10EffectBlendVariable) -> *mut ID3D10EffectMatrixVariable {
    d3d10_effect_variable_AsMatrix(iface as *mut ID3D10EffectVariable)
}
unsafe extern "system" fn d3d10_effect_blend_variable_AsString(iface: *mut ID3D10EffectBlendVariable) -> *mut ID3D10EffectStringVariable {
    return d3d10_effect_variable_AsString(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_AsShaderResource(
    iface: *mut ID3D10EffectBlendVariable,
) -> *mut ID3D10EffectShaderResourceVariable {
    return d3d10_effect_variable_AsShaderResource(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_AsRenderTargetView(
    iface: *mut ID3D10EffectBlendVariable,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    return d3d10_effect_variable_AsRenderTargetView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_AsDepthStencilView(
    iface: *mut ID3D10EffectBlendVariable,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    return d3d10_effect_variable_AsDepthStencilView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_AsConstantBuffer(
    iface: *mut ID3D10EffectBlendVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_AsConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_AsShader(iface: *mut ID3D10EffectBlendVariable) -> *mut ID3D10EffectShaderVariable {
    return d3d10_effect_variable_AsShader(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_AsBlend(iface: *mut ID3D10EffectBlendVariable) -> *mut ID3D10EffectBlendVariable {
    return d3d10_effect_variable_AsBlend(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_AsDepthStencil(iface: *mut ID3D10EffectBlendVariable) -> *mut ID3D10EffectDepthStencilVariable {
    return d3d10_effect_variable_AsDepthStencil(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_AsRasterizer(
    iface: *mut ID3D10EffectBlendVariable,
) -> *mut ID3D10EffectRasterizerVariable {
    return d3d10_effect_variable_AsRasterizer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_AsSampler(
    iface: *mut ID3D10EffectBlendVariable,
) -> *mut ID3D10EffectSamplerVariable {
    return d3d10_effect_variable_AsSampler(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_blend_variable_SetRawValue(iface: *mut ID3D10EffectBlendVariable, data: *mut ::core::ffi::c_void, offset: UINT, count: UINT) -> HRESULT {
    return d3d10_effect_variable_SetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}
unsafe extern "system" fn d3d10_effect_blend_variable_GetRawValue(
    iface: *mut ID3D10EffectBlendVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    return d3d10_effect_variable_GetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}

unsafe extern "system" fn d3d10_effect_blend_variable_GetBlendState(iface: *mut ID3D10EffectBlendVariable, index: UINT, blend_state: *mut *mut ID3D10BlendState) -> HRESULT {
    let mut v: *mut d3d10_effect_variable = impl_from_ID3D10EffectBlendVariable(iface);

    if ((*(*iface).lpVtbl).IsValid.unwrap_unchecked())(iface) == 0 {
        WARN!("Invalid variable.\n");
        return E_FAIL;
    }

    v = d3d10_get_state_variable(v, index as core::ffi::c_uint, core::ptr::addr_of_mut!((*(*v).effect).blend_states));
    if v.is_null() {
        return E_FAIL;
    }

    *blend_state = (*v).u.state.object.blend;
    if !(*blend_state).is_null() {
        ID3D10BlendState_AddRef(*blend_state);
    }

    return S_OK;
}

unsafe extern "system" fn d3d10_effect_blend_variable_GetBackingStore(iface: *mut ID3D10EffectBlendVariable, index: UINT, desc: *mut D3D10_BLEND_DESC) -> HRESULT {
    let mut v: *mut d3d10_effect_variable = impl_from_ID3D10EffectBlendVariable(iface);

    if ((*(*iface).lpVtbl).IsValid.unwrap_unchecked())(iface) == 0 {
        WARN!("Invalid variable.\n");
        return E_FAIL;
    }

    v = d3d10_get_state_variable(v, index, core::ptr::addr_of_mut!((*(*v).effect).blend_states));
    if v.is_null() {
        return E_FAIL;
    }

    d3d10_effect_update_dependent_props(core::ptr::addr_of_mut!((*v).u.state.dependencies), core::ptr::addr_of_mut!((*v).u.state.desc) as *mut core::ffi::c_void);

    *desc = (*v).u.state.desc.blend;

    return S_OK;
}
unsafe extern "C" fn impl_from_ID3D10EffectDepthStencilVariable(
    iface: *mut ID3D10EffectDepthStencilVariable,
) -> *mut d3d10_effect_variable {
    (iface as usize).wrapping_sub(
        core::mem::offset_of!(d3d10_effect_variable, ID3D10EffectVariable_iface) as usize,
    ) as *mut d3d10_effect_variable
}

unsafe extern "system" fn d3d10_effect_depth_stencil_variable_IsValid(iface: *mut ID3D10EffectDepthStencilVariable) -> BOOL {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectDepthStencilVariable(iface);

    (v != core::ptr::addr_of_mut!(null_depth_stencil_variable)) as BOOL
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_GetType(
    iface: *mut ID3D10EffectDepthStencilVariable,
) -> *mut ID3D10EffectType {
    return d3d10_effect_variable_GetType(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_GetDesc(iface: *mut ID3D10EffectDepthStencilVariable, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    return d3d10_effect_variable_GetDesc(iface as *mut ID3D10EffectVariable, desc);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_GetAnnotationByIndex(
    iface: *mut ID3D10EffectDepthStencilVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_GetAnnotationByName(
    iface: *mut ID3D10EffectDepthStencilVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByName(iface as *mut ID3D10EffectVariable, name);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_GetMemberByIndex(
    iface: *mut ID3D10EffectDepthStencilVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_GetMemberByName(
    iface: *mut ID3D10EffectDepthStencilVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByName(iface as *mut ID3D10EffectVariable, name);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_GetMemberBySemantic(
    iface: *mut ID3D10EffectDepthStencilVariable,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberBySemantic(iface as *mut ID3D10EffectVariable, semantic)
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_GetElement(iface: *mut ID3D10EffectDepthStencilVariable, index: UINT) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetElement(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_GetParentConstantBuffer(
    iface: *mut ID3D10EffectDepthStencilVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_GetParentConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_AsScalar(
    iface: *mut ID3D10EffectDepthStencilVariable,
) -> *mut ID3D10EffectScalarVariable {
    return d3d10_effect_variable_AsScalar(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_AsVector(iface: *mut ID3D10EffectDepthStencilVariable) -> *mut ID3D10EffectVectorVariable {
    return d3d10_effect_variable_AsVector(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_AsMatrix(
    iface: *mut ID3D10EffectDepthStencilVariable,
) -> *mut ID3D10EffectMatrixVariable {
    return d3d10_effect_variable_AsMatrix(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_AsString(
    iface: *mut ID3D10EffectDepthStencilVariable,
) -> *mut ID3D10EffectStringVariable {
    return d3d10_effect_variable_AsString(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_AsShaderResource(
    iface: *mut ID3D10EffectDepthStencilVariable,
) -> *mut ID3D10EffectShaderResourceVariable {
    return d3d10_effect_variable_AsShaderResource(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_AsRenderTargetView(
    iface: *mut ID3D10EffectDepthStencilVariable,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    return d3d10_effect_variable_AsRenderTargetView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_AsDepthStencilView(
    iface: *mut ID3D10EffectDepthStencilVariable,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    return d3d10_effect_variable_AsDepthStencilView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_AsConstantBuffer(
    iface: *mut ID3D10EffectDepthStencilVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_AsConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_AsShader(
    iface: *mut ID3D10EffectDepthStencilVariable,
) -> *mut ID3D10EffectShaderVariable {
    return d3d10_effect_variable_AsShader(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_AsBlend(iface: *mut ID3D10EffectDepthStencilVariable) -> *mut ID3D10EffectBlendVariable {
    return d3d10_effect_variable_AsBlend(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_AsDepthStencil(iface: *mut ID3D10EffectDepthStencilVariable) -> *mut ID3D10EffectDepthStencilVariable {
    return d3d10_effect_variable_AsDepthStencil(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_AsRasterizer(iface: *mut ID3D10EffectDepthStencilVariable) -> *mut ID3D10EffectRasterizerVariable {
    return d3d10_effect_variable_AsRasterizer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_AsSampler(
    iface: *mut ID3D10EffectDepthStencilVariable,
) -> *mut ID3D10EffectSamplerVariable {
    return d3d10_effect_variable_AsSampler(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_SetRawValue(iface: *mut ID3D10EffectDepthStencilVariable, data: *mut ::core::ffi::c_void, offset: UINT, count: UINT) -> HRESULT {
    return d3d10_effect_variable_SetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}
unsafe extern "system" fn d3d10_effect_depth_stencil_variable_GetRawValue(
    iface: *mut ID3D10EffectDepthStencilVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    return d3d10_effect_variable_GetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}

unsafe extern "system" fn d3d10_effect_depth_stencil_variable_GetDepthStencilState(iface: *mut ID3D10EffectDepthStencilVariable, index: UINT, depth_stencil_state: *mut *mut ID3D10DepthStencilState) -> HRESULT {
    let mut v: *mut d3d10_effect_variable = impl_from_ID3D10EffectDepthStencilVariable(iface);
    if (*(*iface).lpVtbl).IsValid.unwrap_unchecked()(iface) == 0 {
        WARN!(b"Invalid variable.\n\0".as_ptr() as *const core::ffi::c_char);
        return E_FAIL;
    }
    v = d3d10_get_state_variable(v, index as core::ffi::c_uint, core::ptr::addr_of_mut!((*(*v).effect).ds_states));
    if v.is_null() {
        return E_FAIL;
    }
    *depth_stencil_state = (*v).u.state.object.depth_stencil;
    if !(*depth_stencil_state).is_null() {
        ID3D10DepthStencilState_AddRef(*depth_stencil_state);
    }
    return S_OK;
}

unsafe extern "system" fn d3d10_effect_depth_stencil_variable_GetBackingStore(
    mut iface: *mut ID3D10EffectDepthStencilVariable,
    mut index: UINT,
    mut desc: *mut D3D10_DEPTH_STENCIL_DESC,
) -> HRESULT {
    let mut v: *mut d3d10_effect_variable = impl_from_ID3D10EffectDepthStencilVariable(iface);

    if (*(*iface).lpVtbl).IsValid.unwrap_unchecked()(iface) == 0 {
        WARN!("Invalid variable.\n");
        return E_FAIL;
    }

    v = d3d10_get_state_variable(v, index as core::ffi::c_uint, &raw mut (*(*v).effect).ds_states);
    if v.is_null() {
        return E_FAIL;
    }

    d3d10_effect_update_dependent_props(
        &raw mut (*v).u.state.dependencies,
        &raw mut (*v).u.state.desc as *mut core::ffi::c_void,
    );

    *desc = (*v).u.state.desc.depth_stencil;

    return S_OK;
}
unsafe extern "C" fn impl_from_ID3D10EffectRasterizerVariable(
    iface: *mut ID3D10EffectRasterizerVariable,
) -> *mut d3d10_effect_variable {
    (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(d3d10_effect_variable, ID3D10EffectVariable_iface)
            as ULONG_PTR,
    ) as *mut d3d10_effect_variable
}

unsafe extern "system" fn d3d10_effect_rasterizer_variable_IsValid(iface: *mut ID3D10EffectRasterizerVariable) -> BOOL {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectRasterizerVariable(iface);

    (v != core::ptr::addr_of_mut!(null_rasterizer_variable)) as BOOL
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_GetType(iface: *mut ID3D10EffectRasterizerVariable) -> *mut ID3D10EffectType {
    return d3d10_effect_variable_GetType(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_GetDesc(iface: *mut ID3D10EffectRasterizerVariable, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    return d3d10_effect_variable_GetDesc(iface as *mut ID3D10EffectVariable, desc);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_GetAnnotationByIndex(
    iface: *mut ID3D10EffectRasterizerVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetAnnotationByIndex(iface as *mut ID3D10EffectVariable, index)
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_GetAnnotationByName(
    iface: *mut ID3D10EffectRasterizerVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByName(iface as *mut ID3D10EffectVariable, name);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_GetMemberByIndex(
    iface: *mut ID3D10EffectRasterizerVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_GetMemberByName(
    iface: *mut ID3D10EffectRasterizerVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByName(iface as *mut ID3D10EffectVariable, name);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_GetMemberBySemantic(
    iface: *mut ID3D10EffectRasterizerVariable,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberBySemantic(iface as *mut ID3D10EffectVariable, semantic);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_GetElement(iface: *mut ID3D10EffectRasterizerVariable, index: UINT) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetElement(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_GetParentConstantBuffer(
    iface: *mut ID3D10EffectRasterizerVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_GetParentConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_AsScalar(
    iface: *mut ID3D10EffectRasterizerVariable,
) -> *mut ID3D10EffectScalarVariable {
    return d3d10_effect_variable_AsScalar(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_AsVector(
    iface: *mut ID3D10EffectRasterizerVariable,
) -> *mut ID3D10EffectVectorVariable {
    return d3d10_effect_variable_AsVector(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_AsMatrix(
    iface: *mut ID3D10EffectRasterizerVariable,
) -> *mut ID3D10EffectMatrixVariable {
    return d3d10_effect_variable_AsMatrix(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_AsString(
    iface: *mut ID3D10EffectRasterizerVariable,
) -> *mut ID3D10EffectStringVariable {
    return d3d10_effect_variable_AsString(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_AsShaderResource(
    iface: *mut ID3D10EffectRasterizerVariable,
) -> *mut ID3D10EffectShaderResourceVariable {
    return d3d10_effect_variable_AsShaderResource(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_AsRenderTargetView(
    iface: *mut ID3D10EffectRasterizerVariable,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    return d3d10_effect_variable_AsRenderTargetView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_AsDepthStencilView(
    iface: *mut ID3D10EffectRasterizerVariable,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    return d3d10_effect_variable_AsDepthStencilView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_AsConstantBuffer(
    iface: *mut ID3D10EffectRasterizerVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_AsConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_AsShader(iface: *mut ID3D10EffectRasterizerVariable) -> *mut ID3D10EffectShaderVariable {
    return d3d10_effect_variable_AsShader(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_AsBlend(iface: *mut ID3D10EffectRasterizerVariable) -> *mut ID3D10EffectBlendVariable {
    return d3d10_effect_variable_AsBlend(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_AsDepthStencil(iface: *mut ID3D10EffectRasterizerVariable) -> *mut ID3D10EffectDepthStencilVariable {
    return d3d10_effect_variable_AsDepthStencil(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_AsRasterizer(iface: *mut ID3D10EffectRasterizerVariable) -> *mut ID3D10EffectRasterizerVariable {
    return d3d10_effect_variable_AsRasterizer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_AsSampler(
    iface: *mut ID3D10EffectRasterizerVariable,
) -> *mut ID3D10EffectSamplerVariable {
    return d3d10_effect_variable_AsSampler(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_SetRawValue(iface: *mut ID3D10EffectRasterizerVariable, data: *mut ::core::ffi::c_void, offset: UINT, count: UINT) -> HRESULT {
    return d3d10_effect_variable_SetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}
unsafe extern "system" fn d3d10_effect_rasterizer_variable_GetRawValue(
    iface: *mut ID3D10EffectRasterizerVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    return d3d10_effect_variable_GetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}

unsafe extern "system" fn d3d10_effect_rasterizer_variable_GetRasterizerState(iface: *mut ID3D10EffectRasterizerVariable, index: UINT, rasterizer_state: *mut *mut ID3D10RasterizerState) -> HRESULT {
    let mut v: *mut d3d10_effect_variable = impl_from_ID3D10EffectRasterizerVariable(iface);
    if ((*(*iface).lpVtbl).IsValid.unwrap_unchecked())(iface) == 0 {
        WARN!(b"Invalid variable.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }
    v = d3d10_get_state_variable(v, index, core::ptr::addr_of_mut!((*(*v).effect).rs_states));
    if v.is_null() {
        return E_FAIL;
    }
    *rasterizer_state = (*v).u.state.object.rasterizer;
    if !(*rasterizer_state).is_null() {
        ID3D10RasterizerState_AddRef(*rasterizer_state);
    }
    return S_OK;
}

unsafe extern "system" fn d3d10_effect_rasterizer_variable_GetBackingStore(iface: *mut ID3D10EffectRasterizerVariable, index: UINT, desc: *mut D3D10_RASTERIZER_DESC) -> HRESULT {
    let mut v: *mut d3d10_effect_variable = impl_from_ID3D10EffectRasterizerVariable(iface);

    if ((*(*iface).lpVtbl).IsValid.unwrap_unchecked())(iface) == 0 {
        WARN!(b"Invalid variable.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    v = d3d10_get_state_variable(v, index, core::ptr::addr_of_mut!((*(*v).effect).rs_states));
    if v.is_null() {
        return E_FAIL;
    }

    d3d10_effect_update_dependent_props(
        core::ptr::addr_of_mut!((*v).u.state.dependencies),
        core::ptr::addr_of_mut!((*v).u.state.desc) as *mut core::ffi::c_void,
    );

    *desc = (*v).u.state.desc.rasterizer;

    return S_OK;
}
unsafe extern "C" fn impl_from_ID3D10EffectSamplerVariable(
    iface: *mut ID3D10EffectSamplerVariable,
) -> *mut d3d10_effect_variable {
    (iface as *mut u8).sub(core::mem::offset_of!(d3d10_effect_variable, ID3D10EffectVariable_iface))
        as *mut d3d10_effect_variable
}

unsafe extern "system" fn d3d10_effect_sampler_variable_IsValid(iface: *mut ID3D10EffectSamplerVariable) -> BOOL {
    let v: *mut d3d10_effect_variable = impl_from_ID3D10EffectSamplerVariable(iface);

    (v != core::ptr::addr_of_mut!(null_sampler_variable)) as BOOL
}
unsafe extern "system" fn d3d10_effect_sampler_variable_GetType(iface: *mut ID3D10EffectSamplerVariable) -> *mut ID3D10EffectType {
    return d3d10_effect_variable_GetType(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_GetDesc(iface: *mut ID3D10EffectSamplerVariable, desc: *mut D3D10_EFFECT_VARIABLE_DESC) -> HRESULT {
    return d3d10_effect_variable_GetDesc(iface as *mut ID3D10EffectVariable, desc);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_GetAnnotationByIndex(
    iface: *mut ID3D10EffectSamplerVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetAnnotationByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_GetAnnotationByName(
    iface: *mut ID3D10EffectSamplerVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetAnnotationByName(iface as *mut ID3D10EffectVariable, name)
}
unsafe extern "system" fn d3d10_effect_sampler_variable_GetMemberByIndex(
    iface: *mut ID3D10EffectSamplerVariable,
    index: UINT,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberByIndex(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_GetMemberByName(
    iface: *mut ID3D10EffectSamplerVariable,
    name: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    d3d10_effect_variable_GetMemberByName(iface as *mut ID3D10EffectVariable, name)
}
unsafe extern "system" fn d3d10_effect_sampler_variable_GetMemberBySemantic(
    iface: *mut ID3D10EffectSamplerVariable,
    semantic: *const core::ffi::c_char,
) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetMemberBySemantic(iface as *mut ID3D10EffectVariable, semantic);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_GetElement(iface: *mut ID3D10EffectSamplerVariable, index: UINT) -> *mut ID3D10EffectVariable {
    return d3d10_effect_variable_GetElement(iface as *mut ID3D10EffectVariable, index);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_GetParentConstantBuffer(
    iface: *mut ID3D10EffectSamplerVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_GetParentConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_AsScalar(
    iface: *mut ID3D10EffectSamplerVariable,
) -> *mut ID3D10EffectScalarVariable {
    return d3d10_effect_variable_AsScalar(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_AsVector(
    iface: *mut ID3D10EffectSamplerVariable,
) -> *mut ID3D10EffectVectorVariable {
    return d3d10_effect_variable_AsVector(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_AsMatrix(
    iface: *mut ID3D10EffectSamplerVariable,
) -> *mut ID3D10EffectMatrixVariable {
    return d3d10_effect_variable_AsMatrix(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_AsString(iface: *mut ID3D10EffectSamplerVariable) -> *mut ID3D10EffectStringVariable {
    return d3d10_effect_variable_AsString(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_AsShaderResource(
    iface: *mut ID3D10EffectSamplerVariable,
) -> *mut ID3D10EffectShaderResourceVariable {
    return d3d10_effect_variable_AsShaderResource(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_AsRenderTargetView(
    iface: *mut ID3D10EffectSamplerVariable,
) -> *mut ID3D10EffectRenderTargetViewVariable {
    return d3d10_effect_variable_AsRenderTargetView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_AsDepthStencilView(
    iface: *mut ID3D10EffectSamplerVariable,
) -> *mut ID3D10EffectDepthStencilViewVariable {
    return d3d10_effect_variable_AsDepthStencilView(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_AsConstantBuffer(
    iface: *mut ID3D10EffectSamplerVariable,
) -> *mut ID3D10EffectConstantBuffer {
    return d3d10_effect_variable_AsConstantBuffer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_AsShader(iface: *mut ID3D10EffectSamplerVariable) -> *mut ID3D10EffectShaderVariable {
    return d3d10_effect_variable_AsShader(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_AsBlend(iface: *mut ID3D10EffectSamplerVariable) -> *mut ID3D10EffectBlendVariable {
    return d3d10_effect_variable_AsBlend(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_AsDepthStencil(iface: *mut ID3D10EffectSamplerVariable) -> *mut ID3D10EffectDepthStencilVariable {
    return d3d10_effect_variable_AsDepthStencil(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_AsRasterizer(iface: *mut ID3D10EffectSamplerVariable) -> *mut ID3D10EffectRasterizerVariable {
    return d3d10_effect_variable_AsRasterizer(iface as *mut ID3D10EffectVariable);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_AsSampler(
    iface: *mut ID3D10EffectSamplerVariable,
) -> *mut ID3D10EffectSamplerVariable {
    return d3d10_effect_variable_AsSampler(iface as *mut ID3D10EffectVariable);
}

unsafe extern "system" fn d3d10_effect_sampler_variable_SetRawValue(
    iface: *mut ID3D10EffectSamplerVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    return d3d10_effect_variable_SetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}
unsafe extern "system" fn d3d10_effect_sampler_variable_GetRawValue(
    iface: *mut ID3D10EffectSamplerVariable,
    data: *mut ::core::ffi::c_void,
    offset: UINT,
    count: UINT,
) -> HRESULT {
    return d3d10_effect_variable_GetRawValue(iface as *mut ID3D10EffectVariable, data, offset, count);
}

unsafe extern "system" fn d3d10_effect_sampler_variable_GetSampler(iface: *mut ID3D10EffectSamplerVariable, index: UINT, sampler: *mut *mut ID3D10SamplerState) -> HRESULT {
    let mut v: *mut d3d10_effect_variable = impl_from_ID3D10EffectSamplerVariable(iface);

    if (*(*iface).lpVtbl).IsValid.unwrap_unchecked()(iface) == 0 {
        WARN!(b"Invalid variable.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    v = d3d10_get_state_variable(v, index as core::ffi::c_uint, core::ptr::addr_of_mut!((*(*v).effect).samplers));
    if v.is_null() {
        return E_FAIL;
    }

    *sampler = (*v).u.state.object.sampler;
    if !(*sampler).is_null() {
        ID3D10SamplerState_AddRef(*sampler);
    }

    S_OK
}

unsafe extern "system" fn d3d10_effect_sampler_variable_GetBackingStore(
    iface: *mut ID3D10EffectSamplerVariable,
    index: UINT,
    desc: *mut D3D10_SAMPLER_DESC,
) -> HRESULT {
    let mut v: *mut d3d10_effect_variable = impl_from_ID3D10EffectSamplerVariable(iface);

    if ((*(*iface).lpVtbl).IsValid.unwrap_unchecked())(iface) == 0 {
        WARN!(b"Invalid variable.\n\0".as_ptr() as *const core::ffi::c_char);
        return E_FAIL;
    }

    v = d3d10_get_state_variable(v, index, &raw mut (*(*v).effect).samplers);
    if v.is_null() {
        return E_FAIL;
    }

    d3d10_effect_update_dependent_props(
        &raw mut (*v).u.state.dependencies,
        &raw mut (*v).u.state.desc as *mut core::ffi::c_void,
    );

    *desc = (*v).u.state.desc.sampler.desc;

    S_OK
}
unsafe extern "C" fn impl_from_ID3D10EffectType(iface: *mut ID3D10EffectType) -> *mut d3d10_effect_type {
    CONTAINING_RECORD!(iface, d3d10_effect_type, ID3D10EffectType_iface)
}

unsafe extern "system" fn d3d10_effect_type_IsValid(iface: *mut ID3D10EffectType) -> BOOL {
    let This: *mut d3d10_effect_type = impl_from_ID3D10EffectType(iface);

    (This != core::ptr::addr_of_mut!(null_type)) as BOOL
}

unsafe extern "system" fn d3d10_effect_type_GetDesc(iface: *mut ID3D10EffectType, desc: *mut D3D10_EFFECT_TYPE_DESC) -> HRESULT {
    let This: *mut d3d10_effect_type = impl_from_ID3D10EffectType(iface);

    if This == core::ptr::addr_of_mut!(null_type) {
        WARN!(b"Null type specified\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    if desc.is_null() {
        WARN!(b"Invalid argument specified\n\0".as_ptr() as PCHAR);
        return E_INVALIDARG;
    }

    (*desc).TypeName = (*This).name;
    (*desc).Class = (*This).type_class;
    (*desc).Type = (*This).basetype;
    (*desc).Elements = (*This).element_count as UINT;
    (*desc).Members = (*This).member_count as UINT;
    (*desc).Rows = (*This).row_count as UINT;
    (*desc).Columns = (*This).column_count as UINT;
    (*desc).PackedSize = (*This).size_packed as UINT;
    (*desc).UnpackedSize = (*This).size_unpacked as UINT;
    (*desc).Stride = (*This).stride as UINT;

    return S_OK;
}
unsafe extern "system" fn d3d10_effect_type_GetMemberTypeByIndex(iface: *mut ID3D10EffectType, index: UINT) -> *mut ID3D10EffectType {
    let This: *mut d3d10_effect_type = impl_from_ID3D10EffectType(iface);
    let mut t: *mut d3d10_effect_type;

    if index >= (*This).member_count {
        WARN!(b"Invalid index specified\n\0".as_ptr() as PCHAR);
        return &raw mut null_type.ID3D10EffectType_iface;
    }

    t = (*(*This).members.offset(index as isize)).type_;

    return &raw mut (*t).ID3D10EffectType_iface;
}
unsafe extern "system" fn d3d10_effect_type_GetMemberTypeByName(iface: *mut ID3D10EffectType, name: *const core::ffi::c_char) -> *mut ID3D10EffectType {
    let This: *mut d3d10_effect_type = impl_from_ID3D10EffectType(iface);
    let mut i: u32;

    if name.is_null() {
        WARN!(b"Invalid name specified\n\0".as_ptr() as PCHAR);
        return core::ptr::addr_of_mut!(null_type.ID3D10EffectType_iface);
    }

    i = 0;
    while i < (*This).member_count {
        let typem: *mut d3d10_effect_type_member = (*This).members.offset(i as isize);

        if !(*typem).name.is_null() && strcmp((*typem).name, name) == 0 {
            return core::ptr::addr_of_mut!((*(*typem).type_).ID3D10EffectType_iface);
        }
        i = i.wrapping_add(1);
    }

    WARN!(b"Invalid name specified\n\0".as_ptr() as PCHAR);

    core::ptr::addr_of_mut!(null_type.ID3D10EffectType_iface)
}
unsafe extern "system" fn d3d10_effect_type_GetMemberTypeBySemantic(iface: *mut ID3D10EffectType, semantic: *const core::ffi::c_char) -> *mut ID3D10EffectType {
    let This: *mut d3d10_effect_type = impl_from_ID3D10EffectType(iface);
    let mut i: u32;

    if semantic.is_null() {
        WARN!("Invalid semantic specified\n");
        return core::ptr::addr_of_mut!(null_type.ID3D10EffectType_iface);
    }

    i = 0;
    while i < (*This).member_count {
        let typem: *mut d3d10_effect_type_member = (*This).members.add(i as usize);

        if !(*typem).semantic.is_null() && stricmp((*typem).semantic, semantic) == 0 {
            return core::ptr::addr_of_mut!((*(*typem).type_).ID3D10EffectType_iface);
        }
        i = i.wrapping_add(1);
    }

    WARN!("Invalid semantic specified\n");

    core::ptr::addr_of_mut!(null_type.ID3D10EffectType_iface)
}
unsafe extern "system" fn d3d10_effect_type_GetMemberName(iface: *mut ID3D10EffectType, index: UINT) -> *const core::ffi::c_char {
    let This: *mut d3d10_effect_type = impl_from_ID3D10EffectType(iface);
    let mut typem: *mut d3d10_effect_type_member = core::ptr::null_mut();

    if index >= (*This).member_count {
        WARN!(b"Invalid index specified\n\0".as_ptr() as PCHAR);
        return core::ptr::null();
    }

    typem = (*This).members.offset(index as isize);

    (*typem).name
}
unsafe extern "system" fn d3d10_effect_type_GetMemberSemantic(iface: *mut ID3D10EffectType, index: UINT) -> *const ::core::ffi::c_char {
    let This: *mut d3d10_effect_type = impl_from_ID3D10EffectType(iface);
    let typem: *mut d3d10_effect_type_member;

    if index >= (*This).member_count {
        WARN!(b"Invalid index specified\n\0" as *const u8 as *const ::core::ffi::c_char);
        return core::ptr::null();
    }

    typem = (*This).members.offset(index as isize);

    return (*typem).semantic;
}

unsafe extern "system" fn d3d10_effect_pool_QueryInterface(iface: *mut ID3D10EffectPool, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &IID_ID3D10EffectPool) != false || IsEqualGUID!(riid, &IID_IUnknown) != false {
        IUnknown_AddRef((iface).cast());
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE\n", debugstr_guid(riid));

    *object = core::ptr::null_mut();
    E_NOINTERFACE
}

unsafe extern "system" fn d3d10_effect_pool_AddRef(iface: *mut ID3D10EffectPool) -> ULONG {
    let effect: *mut d3d10_effect = impl_from_ID3D10EffectPool(iface);
    return d3d10_effect_AddRef(core::ptr::addr_of_mut!((*effect).ID3D10Effect_iface));
}

unsafe extern "system" fn d3d10_effect_pool_Release(iface: *mut ID3D10EffectPool) -> ULONG {
    let effect: *mut d3d10_effect = impl_from_ID3D10EffectPool(iface);
    return d3d10_effect_Release(core::ptr::addr_of_mut!((*effect).ID3D10Effect_iface));
}
unsafe extern "system" fn d3d10_effect_pool_AsEffect(iface: *mut ID3D10EffectPool) -> *mut ID3D10Effect {
    let effect: *mut d3d10_effect = impl_from_ID3D10EffectPool(iface);

    return core::ptr::addr_of_mut!((*effect).ID3D10Effect_iface) as *mut ID3D10Effect;
}

unsafe extern "C" fn d3d10_effect_type_compare(key: *const core::ffi::c_void, entry: *const wine_rb_entry) -> core::ffi::c_int {
    let t: *const d3d10_effect_type = WINE_RB_ENTRY_VALUE!(entry, d3d10_effect_type, entry);
    let id: *const DWORD = key as *const DWORD;

    (*id).wrapping_sub((*t).id) as core::ffi::c_int
}
unsafe extern "C" fn d3d10_create_effect(data: *mut core::ffi::c_void, data_size: SIZE_T, device: *mut ID3D10Device, pool: *mut d3d10_effect, flags: u32, effect: *mut *mut d3d10_effect) -> HRESULT {
    let object: *mut d3d10_effect;
    if device.is_null() {
        return (D3DERR_INVALIDCALL) as HRESULT;
    }
    object = calloc(1, core::mem::size_of::<d3d10_effect>()) as *mut d3d10_effect;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    wine_rb_init(&raw mut (*object).types, Some(d3d10_effect_type_compare));
    (*object).ID3D10Effect_iface.lpVtbl = if (flags & (D3D10_EFFECT_IS_POOL as u32)) != 0 {
        &raw const d3d10_effect_pool_effect_vtbl
    } else {
        &raw const d3d10_effect_vtbl
    };
    (*object).ID3D10EffectPool_iface.lpVtbl = &raw const d3d10_effect_pool_vtbl;
    (*object).refcount = 1 as LONG;
    ID3D10Device_AddRef(device);
    (*object).device = device;
    (*object).pool = pool;
    (*object).flags = flags;
    if !pool.is_null() {
        IUnknown_AddRef(&raw mut (*pool).ID3D10Effect_iface as _);
    }

    let hr: HRESULT = d3d10_effect_parse(object, data, data_size);
    if hr < 0 {
        ERR!(b"Failed to parse effect\n\0".as_ptr() as PCHAR);
        IUnknown_Release(&raw mut (*object).ID3D10Effect_iface as _);
        return hr;
    }

    *effect = object;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3D10CreateEffectFromMemory(data: *mut core::ffi::c_void, data_size: SIZE_T, flags: UINT, device: *mut ID3D10Device, effect_pool: *mut ID3D10EffectPool, effect: *mut *mut ID3D10Effect) -> HRESULT {
    let mut object: *mut d3d10_effect = core::ptr::null_mut();
    let mut pool: *mut d3d10_effect = core::ptr::null_mut();
    let mut hr: HRESULT;

    if ((flags & D3D10_EFFECT_COMPILE_CHILD_EFFECT) == 0) != effect_pool.is_null() {
        return E_INVALIDARG;
    }

    if !effect_pool.is_null() {
        pool = unsafe_impl_from_ID3D10EffectPool(effect_pool);
        if pool.is_null() {
            WARN!(b"External pool implementations are not supported.\n\0".as_ptr() as PCHAR);
            return E_INVALIDARG;
        }
    }

    hr = d3d10_create_effect(data, data_size, device, pool, 0, &mut object);
    if hr < 0 {
        WARN!(b"Failed to create an effect, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        return hr;
    }

    *effect = core::ptr::addr_of_mut!((*object).ID3D10Effect_iface);

    hr
}

unsafe extern "system" fn d3d10_effect_pool_effect_QueryInterface(iface: *mut ID3D10Effect, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let effect: *mut d3d10_effect = impl_from_ID3D10Effect(iface);

    IUnknown_QueryInterface((&raw mut (*effect).ID3D10EffectPool_iface).cast(), riid, object)
}

#[no_mangle]
pub unsafe extern "system" fn D3D10CreateEffectPoolFromMemory(data: *mut core::ffi::c_void, data_size: SIZE_T, fx_flags: UINT, device: *mut ID3D10Device, effect_pool: *mut *mut ID3D10EffectPool) -> HRESULT {
    let mut object: *mut d3d10_effect = core::ptr::null_mut();
    let mut hr: HRESULT;

    if data.is_null() {
        return E_INVALIDARG;
    }

    hr = d3d10_create_effect(data, data_size, device, core::ptr::null_mut(), D3D10_EFFECT_IS_POOL, &mut object);
    if hr < 0 {
        WARN!("Failed to create an effect, hr %#lx.\n", hr);
        return hr;
    }

    *effect_pool = core::ptr::addr_of_mut!((*object).ID3D10EffectPool_iface);

    hr
}

// COM vtable tables — generated from effect.c by vtbl_gen.py
/// effect.c:4965 `static const ID3D10EffectVtbl d3d10_effect_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_vtbl: ID3D10EffectVtbl = ID3D10EffectVtbl {
    QueryInterface: Some(d3d10_effect_QueryInterface),
    AddRef: Some(d3d10_effect_AddRef),
    Release: Some(d3d10_effect_Release),
    IsValid: Some(d3d10_effect_IsValid),
    IsPool: Some(d3d10_effect_IsPool),
    GetDevice: Some(d3d10_effect_GetDevice),
    GetDesc: Some(d3d10_effect_GetDesc),
    GetConstantBufferByIndex: Some(d3d10_effect_GetConstantBufferByIndex),
    GetConstantBufferByName: Some(d3d10_effect_GetConstantBufferByName),
    GetVariableByIndex: Some(d3d10_effect_GetVariableByIndex),
    GetVariableByName: Some(d3d10_effect_GetVariableByName),
    GetVariableBySemantic: Some(d3d10_effect_GetVariableBySemantic),
    GetTechniqueByIndex: Some(d3d10_effect_GetTechniqueByIndex),
    GetTechniqueByName: Some(d3d10_effect_GetTechniqueByName),
    Optimize: Some(d3d10_effect_Optimize),
    IsOptimized: Some(d3d10_effect_IsOptimized),
};

/// effect.c:5141 `static const ID3D10EffectTechniqueVtbl d3d10_effect_technique_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_technique_vtbl: ID3D10EffectTechniqueVtbl = ID3D10EffectTechniqueVtbl {
    IsValid: Some(d3d10_effect_technique_IsValid),
    GetDesc: Some(d3d10_effect_technique_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_technique_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_technique_GetAnnotationByName),
    GetPassByIndex: Some(d3d10_effect_technique_GetPassByIndex),
    GetPassByName: Some(d3d10_effect_technique_GetPassByName),
    ComputeStateBlockMask: Some(d3d10_effect_technique_ComputeStateBlockMask),
};

/// effect.c:5526 `static const ID3D10EffectPassVtbl d3d10_effect_pass_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_pass_vtbl: ID3D10EffectPassVtbl = ID3D10EffectPassVtbl {
    IsValid: Some(d3d10_effect_pass_IsValid),
    GetDesc: Some(d3d10_effect_pass_GetDesc),
    GetVertexShaderDesc: Some(d3d10_effect_pass_GetVertexShaderDesc),
    GetGeometryShaderDesc: Some(d3d10_effect_pass_GetGeometryShaderDesc),
    GetPixelShaderDesc: Some(d3d10_effect_pass_GetPixelShaderDesc),
    GetAnnotationByIndex: Some(d3d10_effect_pass_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_pass_GetAnnotationByName),
    Apply: Some(d3d10_effect_pass_Apply),
    ComputeStateBlockMask: Some(d3d10_effect_pass_ComputeStateBlockMask),
};

/// effect.c:5942 `static const ID3D10EffectVariableVtbl d3d10_effect_variable_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_variable_vtbl: ID3D10EffectVariableVtbl = ID3D10EffectVariableVtbl {
    IsValid: Some(d3d10_effect_variable_IsValid),
    GetType: Some(d3d10_effect_variable_GetType),
    GetDesc: Some(d3d10_effect_variable_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_variable_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_variable_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_variable_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_variable_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_variable_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_variable_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_variable_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_variable_AsScalar),
    AsVector: Some(d3d10_effect_variable_AsVector),
    AsMatrix: Some(d3d10_effect_variable_AsMatrix),
    AsString: Some(d3d10_effect_variable_AsString),
    AsShaderResource: Some(d3d10_effect_variable_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_variable_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_variable_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_variable_AsConstantBuffer),
    AsShader: Some(d3d10_effect_variable_AsShader),
    AsBlend: Some(d3d10_effect_variable_AsBlend),
    AsDepthStencil: Some(d3d10_effect_variable_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_variable_AsRasterizer),
    AsSampler: Some(d3d10_effect_variable_AsSampler),
    SetRawValue: Some(d3d10_effect_variable_SetRawValue),
    GetRawValue: Some(d3d10_effect_variable_GetRawValue),
};

/// effect.c:6193 `static const ID3D10EffectConstantBufferVtbl d3d10_effect_constant_buffer_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_constant_buffer_vtbl: ID3D10EffectConstantBufferVtbl = ID3D10EffectConstantBufferVtbl {
    IsValid: Some(d3d10_effect_constant_buffer_IsValid),
    GetType: Some(d3d10_effect_constant_buffer_GetType),
    GetDesc: Some(d3d10_effect_constant_buffer_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_constant_buffer_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_constant_buffer_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_constant_buffer_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_constant_buffer_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_constant_buffer_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_constant_buffer_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_constant_buffer_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_constant_buffer_AsScalar),
    AsVector: Some(d3d10_effect_constant_buffer_AsVector),
    AsMatrix: Some(d3d10_effect_constant_buffer_AsMatrix),
    AsString: Some(d3d10_effect_constant_buffer_AsString),
    AsShaderResource: Some(d3d10_effect_constant_buffer_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_constant_buffer_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_constant_buffer_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_constant_buffer_AsConstantBuffer),
    AsShader: Some(d3d10_effect_constant_buffer_AsShader),
    AsBlend: Some(d3d10_effect_constant_buffer_AsBlend),
    AsDepthStencil: Some(d3d10_effect_constant_buffer_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_constant_buffer_AsRasterizer),
    AsSampler: Some(d3d10_effect_constant_buffer_AsSampler),
    SetRawValue: Some(d3d10_effect_constant_buffer_SetRawValue),
    GetRawValue: Some(d3d10_effect_constant_buffer_GetRawValue),
    SetConstantBuffer: Some(d3d10_effect_constant_buffer_SetConstantBuffer),
    GetConstantBuffer: Some(d3d10_effect_constant_buffer_GetConstantBuffer),
    SetTextureBuffer: Some(d3d10_effect_constant_buffer_SetTextureBuffer),
    GetTextureBuffer: Some(d3d10_effect_constant_buffer_GetTextureBuffer),
};

/// effect.c:6717 `static const ID3D10EffectScalarVariableVtbl d3d10_effect_scalar_variable_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_scalar_variable_vtbl: ID3D10EffectScalarVariableVtbl = ID3D10EffectScalarVariableVtbl {
    IsValid: Some(d3d10_effect_scalar_variable_IsValid),
    GetType: Some(d3d10_effect_scalar_variable_GetType),
    GetDesc: Some(d3d10_effect_scalar_variable_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_scalar_variable_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_scalar_variable_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_scalar_variable_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_scalar_variable_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_scalar_variable_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_scalar_variable_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_scalar_variable_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_scalar_variable_AsScalar),
    AsVector: Some(d3d10_effect_scalar_variable_AsVector),
    AsMatrix: Some(d3d10_effect_scalar_variable_AsMatrix),
    AsString: Some(d3d10_effect_scalar_variable_AsString),
    AsShaderResource: Some(d3d10_effect_scalar_variable_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_scalar_variable_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_scalar_variable_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_scalar_variable_AsConstantBuffer),
    AsShader: Some(d3d10_effect_scalar_variable_AsShader),
    AsBlend: Some(d3d10_effect_scalar_variable_AsBlend),
    AsDepthStencil: Some(d3d10_effect_scalar_variable_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_scalar_variable_AsRasterizer),
    AsSampler: Some(d3d10_effect_scalar_variable_AsSampler),
    SetRawValue: Some(d3d10_effect_scalar_variable_SetRawValue),
    GetRawValue: Some(d3d10_effect_scalar_variable_GetRawValue),
    SetFloat: Some(d3d10_effect_scalar_variable_SetFloat),
    GetFloat: Some(d3d10_effect_scalar_variable_GetFloat),
    SetFloatArray: Some(d3d10_effect_scalar_variable_SetFloatArray),
    GetFloatArray: Some(d3d10_effect_scalar_variable_GetFloatArray),
    SetInt: Some(d3d10_effect_scalar_variable_SetInt),
    GetInt: Some(d3d10_effect_scalar_variable_GetInt),
    SetIntArray: Some(d3d10_effect_scalar_variable_SetIntArray),
    GetIntArray: Some(d3d10_effect_scalar_variable_GetIntArray),
    SetBool: Some(d3d10_effect_scalar_variable_SetBool),
    GetBool: Some(d3d10_effect_scalar_variable_GetBool),
    SetBoolArray: Some(d3d10_effect_scalar_variable_SetBoolArray),
    GetBoolArray: Some(d3d10_effect_scalar_variable_GetBoolArray),
};

/// effect.c:7054 `static const ID3D10EffectVectorVariableVtbl d3d10_effect_vector_variable_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_vector_variable_vtbl: ID3D10EffectVectorVariableVtbl = ID3D10EffectVectorVariableVtbl {
    IsValid: Some(d3d10_effect_vector_variable_IsValid),
    GetType: Some(d3d10_effect_vector_variable_GetType),
    GetDesc: Some(d3d10_effect_vector_variable_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_vector_variable_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_vector_variable_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_vector_variable_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_vector_variable_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_vector_variable_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_vector_variable_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_vector_variable_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_vector_variable_AsScalar),
    AsVector: Some(d3d10_effect_vector_variable_AsVector),
    AsMatrix: Some(d3d10_effect_vector_variable_AsMatrix),
    AsString: Some(d3d10_effect_vector_variable_AsString),
    AsShaderResource: Some(d3d10_effect_vector_variable_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_vector_variable_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_vector_variable_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_vector_variable_AsConstantBuffer),
    AsShader: Some(d3d10_effect_vector_variable_AsShader),
    AsBlend: Some(d3d10_effect_vector_variable_AsBlend),
    AsDepthStencil: Some(d3d10_effect_vector_variable_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_vector_variable_AsRasterizer),
    AsSampler: Some(d3d10_effect_vector_variable_AsSampler),
    SetRawValue: Some(d3d10_effect_vector_variable_SetRawValue),
    GetRawValue: Some(d3d10_effect_vector_variable_GetRawValue),
    SetBoolVector: Some(d3d10_effect_vector_variable_SetBoolVector),
    SetIntVector: Some(d3d10_effect_vector_variable_SetIntVector),
    SetFloatVector: Some(d3d10_effect_vector_variable_SetFloatVector),
    GetBoolVector: Some(d3d10_effect_vector_variable_GetBoolVector),
    GetIntVector: Some(d3d10_effect_vector_variable_GetIntVector),
    GetFloatVector: Some(d3d10_effect_vector_variable_GetFloatVector),
    SetBoolVectorArray: Some(d3d10_effect_vector_variable_SetBoolVectorArray),
    SetIntVectorArray: Some(d3d10_effect_vector_variable_SetIntVectorArray),
    SetFloatVectorArray: Some(d3d10_effect_vector_variable_SetFloatVectorArray),
    GetBoolVectorArray: Some(d3d10_effect_vector_variable_GetBoolVectorArray),
    GetIntVectorArray: Some(d3d10_effect_vector_variable_GetIntVectorArray),
    GetFloatVectorArray: Some(d3d10_effect_vector_variable_GetFloatVectorArray),
};

/// effect.c:7500 `static const ID3D10EffectMatrixVariableVtbl d3d10_effect_matrix_variable_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_matrix_variable_vtbl: ID3D10EffectMatrixVariableVtbl = ID3D10EffectMatrixVariableVtbl {
    IsValid: Some(d3d10_effect_matrix_variable_IsValid),
    GetType: Some(d3d10_effect_matrix_variable_GetType),
    GetDesc: Some(d3d10_effect_matrix_variable_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_matrix_variable_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_matrix_variable_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_matrix_variable_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_matrix_variable_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_matrix_variable_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_matrix_variable_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_matrix_variable_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_matrix_variable_AsScalar),
    AsVector: Some(d3d10_effect_matrix_variable_AsVector),
    AsMatrix: Some(d3d10_effect_matrix_variable_AsMatrix),
    AsString: Some(d3d10_effect_matrix_variable_AsString),
    AsShaderResource: Some(d3d10_effect_matrix_variable_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_matrix_variable_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_matrix_variable_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_matrix_variable_AsConstantBuffer),
    AsShader: Some(d3d10_effect_matrix_variable_AsShader),
    AsBlend: Some(d3d10_effect_matrix_variable_AsBlend),
    AsDepthStencil: Some(d3d10_effect_matrix_variable_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_matrix_variable_AsRasterizer),
    AsSampler: Some(d3d10_effect_matrix_variable_AsSampler),
    SetRawValue: Some(d3d10_effect_matrix_variable_SetRawValue),
    GetRawValue: Some(d3d10_effect_matrix_variable_GetRawValue),
    SetMatrix: Some(d3d10_effect_matrix_variable_SetMatrix),
    GetMatrix: Some(d3d10_effect_matrix_variable_GetMatrix),
    SetMatrixArray: Some(d3d10_effect_matrix_variable_SetMatrixArray),
    GetMatrixArray: Some(d3d10_effect_matrix_variable_GetMatrixArray),
    SetMatrixTranspose: Some(d3d10_effect_matrix_variable_SetMatrixTranspose),
    GetMatrixTranspose: Some(d3d10_effect_matrix_variable_GetMatrixTranspose),
    SetMatrixTransposeArray: Some(d3d10_effect_matrix_variable_SetMatrixTransposeArray),
    GetMatrixTransposeArray: Some(d3d10_effect_matrix_variable_GetMatrixTransposeArray),
};

/// effect.c:7729 `static const ID3D10EffectStringVariableVtbl d3d10_effect_string_variable_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_string_variable_vtbl: ID3D10EffectStringVariableVtbl = ID3D10EffectStringVariableVtbl {
    IsValid: Some(d3d10_effect_string_variable_IsValid),
    GetType: Some(d3d10_effect_string_variable_GetType),
    GetDesc: Some(d3d10_effect_string_variable_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_string_variable_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_string_variable_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_string_variable_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_string_variable_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_string_variable_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_string_variable_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_string_variable_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_string_variable_AsScalar),
    AsVector: Some(d3d10_effect_string_variable_AsVector),
    AsMatrix: Some(d3d10_effect_string_variable_AsMatrix),
    AsString: Some(d3d10_effect_string_variable_AsString),
    AsShaderResource: Some(d3d10_effect_string_variable_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_string_variable_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_string_variable_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_string_variable_AsConstantBuffer),
    AsShader: Some(d3d10_effect_string_variable_AsShader),
    AsBlend: Some(d3d10_effect_string_variable_AsBlend),
    AsDepthStencil: Some(d3d10_effect_string_variable_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_string_variable_AsRasterizer),
    AsSampler: Some(d3d10_effect_string_variable_AsSampler),
    SetRawValue: Some(d3d10_effect_string_variable_SetRawValue),
    GetRawValue: Some(d3d10_effect_string_variable_GetRawValue),
    GetString: Some(d3d10_effect_string_variable_GetString),
    GetStringArray: Some(d3d10_effect_string_variable_GetStringArray),
};

/// effect.c:8002 `static const ID3D10EffectShaderResourceVariableVtbl d3d10_effect_shader_resource_variable_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_shader_resource_variable_vtbl: ID3D10EffectShaderResourceVariableVtbl = ID3D10EffectShaderResourceVariableVtbl {
    IsValid: Some(d3d10_effect_shader_resource_variable_IsValid),
    GetType: Some(d3d10_effect_shader_resource_variable_GetType),
    GetDesc: Some(d3d10_effect_shader_resource_variable_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_shader_resource_variable_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_shader_resource_variable_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_shader_resource_variable_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_shader_resource_variable_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_shader_resource_variable_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_shader_resource_variable_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_shader_resource_variable_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_shader_resource_variable_AsScalar),
    AsVector: Some(d3d10_effect_shader_resource_variable_AsVector),
    AsMatrix: Some(d3d10_effect_shader_resource_variable_AsMatrix),
    AsString: Some(d3d10_effect_shader_resource_variable_AsString),
    AsShaderResource: Some(d3d10_effect_shader_resource_variable_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_shader_resource_variable_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_shader_resource_variable_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_shader_resource_variable_AsConstantBuffer),
    AsShader: Some(d3d10_effect_shader_resource_variable_AsShader),
    AsBlend: Some(d3d10_effect_shader_resource_variable_AsBlend),
    AsDepthStencil: Some(d3d10_effect_shader_resource_variable_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_shader_resource_variable_AsRasterizer),
    AsSampler: Some(d3d10_effect_shader_resource_variable_AsSampler),
    SetRawValue: Some(d3d10_effect_shader_resource_variable_SetRawValue),
    GetRawValue: Some(d3d10_effect_shader_resource_variable_GetRawValue),
    SetResource: Some(d3d10_effect_shader_resource_variable_SetResource),
    GetResource: Some(d3d10_effect_shader_resource_variable_GetResource),
    SetResourceArray: Some(d3d10_effect_shader_resource_variable_SetResourceArray),
    GetResourceArray: Some(d3d10_effect_shader_resource_variable_GetResourceArray),
};

/// effect.c:8234 `static const ID3D10EffectRenderTargetViewVariableVtbl d3d10_effect_render_target_view_variable_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_render_target_view_variable_vtbl: ID3D10EffectRenderTargetViewVariableVtbl = ID3D10EffectRenderTargetViewVariableVtbl {
    IsValid: Some(d3d10_effect_render_target_view_variable_IsValid),
    GetType: Some(d3d10_effect_render_target_view_variable_GetType),
    GetDesc: Some(d3d10_effect_render_target_view_variable_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_render_target_view_variable_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_render_target_view_variable_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_render_target_view_variable_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_render_target_view_variable_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_render_target_view_variable_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_render_target_view_variable_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_render_target_view_variable_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_render_target_view_variable_AsScalar),
    AsVector: Some(d3d10_effect_render_target_view_variable_AsVector),
    AsMatrix: Some(d3d10_effect_render_target_view_variable_AsMatrix),
    AsString: Some(d3d10_effect_render_target_view_variable_AsString),
    AsShaderResource: Some(d3d10_effect_render_target_view_variable_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_render_target_view_variable_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_render_target_view_variable_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_render_target_view_variable_AsConstantBuffer),
    AsShader: Some(d3d10_effect_render_target_view_variable_AsShader),
    AsBlend: Some(d3d10_effect_render_target_view_variable_AsBlend),
    AsDepthStencil: Some(d3d10_effect_render_target_view_variable_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_render_target_view_variable_AsRasterizer),
    AsSampler: Some(d3d10_effect_render_target_view_variable_AsSampler),
    SetRawValue: Some(d3d10_effect_render_target_view_variable_SetRawValue),
    GetRawValue: Some(d3d10_effect_render_target_view_variable_GetRawValue),
    SetRenderTarget: Some(d3d10_effect_render_target_view_variable_SetRenderTarget),
    GetRenderTarget: Some(d3d10_effect_render_target_view_variable_GetRenderTarget),
    SetRenderTargetArray: Some(d3d10_effect_render_target_view_variable_SetRenderTargetArray),
    GetRenderTargetArray: Some(d3d10_effect_render_target_view_variable_GetRenderTargetArray),
};

/// effect.c:8466 `static const ID3D10EffectDepthStencilViewVariableVtbl d3d10_effect_depth_stencil_view_variable_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_depth_stencil_view_variable_vtbl: ID3D10EffectDepthStencilViewVariableVtbl = ID3D10EffectDepthStencilViewVariableVtbl {
    IsValid: Some(d3d10_effect_depth_stencil_view_variable_IsValid),
    GetType: Some(d3d10_effect_depth_stencil_view_variable_GetType),
    GetDesc: Some(d3d10_effect_depth_stencil_view_variable_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_depth_stencil_view_variable_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_depth_stencil_view_variable_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_depth_stencil_view_variable_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_depth_stencil_view_variable_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_depth_stencil_view_variable_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_depth_stencil_view_variable_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_depth_stencil_view_variable_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_depth_stencil_view_variable_AsScalar),
    AsVector: Some(d3d10_effect_depth_stencil_view_variable_AsVector),
    AsMatrix: Some(d3d10_effect_depth_stencil_view_variable_AsMatrix),
    AsString: Some(d3d10_effect_depth_stencil_view_variable_AsString),
    AsShaderResource: Some(d3d10_effect_depth_stencil_view_variable_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_depth_stencil_view_variable_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_depth_stencil_view_variable_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_depth_stencil_view_variable_AsConstantBuffer),
    AsShader: Some(d3d10_effect_depth_stencil_view_variable_AsShader),
    AsBlend: Some(d3d10_effect_depth_stencil_view_variable_AsBlend),
    AsDepthStencil: Some(d3d10_effect_depth_stencil_view_variable_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_depth_stencil_view_variable_AsRasterizer),
    AsSampler: Some(d3d10_effect_depth_stencil_view_variable_AsSampler),
    SetRawValue: Some(d3d10_effect_depth_stencil_view_variable_SetRawValue),
    GetRawValue: Some(d3d10_effect_depth_stencil_view_variable_GetRawValue),
    SetDepthStencil: Some(d3d10_effect_depth_stencil_view_variable_SetDepthStencil),
    GetDepthStencil: Some(d3d10_effect_depth_stencil_view_variable_GetDepthStencil),
    SetDepthStencilArray: Some(d3d10_effect_depth_stencil_view_variable_SetDepthStencilArray),
    GetDepthStencilArray: Some(d3d10_effect_depth_stencil_view_variable_GetDepthStencilArray),
};

/// effect.c:8862 `static const ID3D10EffectShaderVariableVtbl d3d10_effect_shader_variable_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_shader_variable_vtbl: ID3D10EffectShaderVariableVtbl = ID3D10EffectShaderVariableVtbl {
    IsValid: Some(d3d10_effect_shader_variable_IsValid),
    GetType: Some(d3d10_effect_shader_variable_GetType),
    GetDesc: Some(d3d10_effect_shader_variable_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_shader_variable_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_shader_variable_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_shader_variable_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_shader_variable_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_shader_variable_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_shader_variable_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_shader_variable_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_shader_variable_AsScalar),
    AsVector: Some(d3d10_effect_shader_variable_AsVector),
    AsMatrix: Some(d3d10_effect_shader_variable_AsMatrix),
    AsString: Some(d3d10_effect_shader_variable_AsString),
    AsShaderResource: Some(d3d10_effect_shader_variable_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_shader_variable_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_shader_variable_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_shader_variable_AsConstantBuffer),
    AsShader: Some(d3d10_effect_shader_variable_AsShader),
    AsBlend: Some(d3d10_effect_shader_variable_AsBlend),
    AsDepthStencil: Some(d3d10_effect_shader_variable_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_shader_variable_AsRasterizer),
    AsSampler: Some(d3d10_effect_shader_variable_AsSampler),
    SetRawValue: Some(d3d10_effect_shader_variable_SetRawValue),
    GetRawValue: Some(d3d10_effect_shader_variable_GetRawValue),
    GetShaderDesc: Some(d3d10_effect_shader_variable_GetShaderDesc),
    GetVertexShader: Some(d3d10_effect_shader_variable_GetVertexShader),
    GetGeometryShader: Some(d3d10_effect_shader_variable_GetGeometryShader),
    GetPixelShader: Some(d3d10_effect_shader_variable_GetPixelShader),
    GetInputSignatureElementDesc: Some(d3d10_effect_shader_variable_GetInputSignatureElementDesc),
    GetOutputSignatureElementDesc: Some(d3d10_effect_shader_variable_GetOutputSignatureElementDesc),
};

/// effect.c:9105 `static const ID3D10EffectBlendVariableVtbl d3d10_effect_blend_variable_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_blend_variable_vtbl: ID3D10EffectBlendVariableVtbl = ID3D10EffectBlendVariableVtbl {
    IsValid: Some(d3d10_effect_blend_variable_IsValid),
    GetType: Some(d3d10_effect_blend_variable_GetType),
    GetDesc: Some(d3d10_effect_blend_variable_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_blend_variable_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_blend_variable_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_blend_variable_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_blend_variable_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_blend_variable_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_blend_variable_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_blend_variable_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_blend_variable_AsScalar),
    AsVector: Some(d3d10_effect_blend_variable_AsVector),
    AsMatrix: Some(d3d10_effect_blend_variable_AsMatrix),
    AsString: Some(d3d10_effect_blend_variable_AsString),
    AsShaderResource: Some(d3d10_effect_blend_variable_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_blend_variable_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_blend_variable_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_blend_variable_AsConstantBuffer),
    AsShader: Some(d3d10_effect_blend_variable_AsShader),
    AsBlend: Some(d3d10_effect_blend_variable_AsBlend),
    AsDepthStencil: Some(d3d10_effect_blend_variable_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_blend_variable_AsRasterizer),
    AsSampler: Some(d3d10_effect_blend_variable_AsSampler),
    SetRawValue: Some(d3d10_effect_blend_variable_SetRawValue),
    GetRawValue: Some(d3d10_effect_blend_variable_GetRawValue),
    GetBlendState: Some(d3d10_effect_blend_variable_GetBlendState),
    GetBackingStore: Some(d3d10_effect_blend_variable_GetBackingStore),
};

/// effect.c:9346 `static const ID3D10EffectDepthStencilVariableVtbl d3d10_effect_depth_stencil_variable_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_depth_stencil_variable_vtbl: ID3D10EffectDepthStencilVariableVtbl = ID3D10EffectDepthStencilVariableVtbl {
    IsValid: Some(d3d10_effect_depth_stencil_variable_IsValid),
    GetType: Some(d3d10_effect_depth_stencil_variable_GetType),
    GetDesc: Some(d3d10_effect_depth_stencil_variable_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_depth_stencil_variable_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_depth_stencil_variable_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_depth_stencil_variable_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_depth_stencil_variable_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_depth_stencil_variable_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_depth_stencil_variable_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_depth_stencil_variable_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_depth_stencil_variable_AsScalar),
    AsVector: Some(d3d10_effect_depth_stencil_variable_AsVector),
    AsMatrix: Some(d3d10_effect_depth_stencil_variable_AsMatrix),
    AsString: Some(d3d10_effect_depth_stencil_variable_AsString),
    AsShaderResource: Some(d3d10_effect_depth_stencil_variable_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_depth_stencil_variable_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_depth_stencil_variable_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_depth_stencil_variable_AsConstantBuffer),
    AsShader: Some(d3d10_effect_depth_stencil_variable_AsShader),
    AsBlend: Some(d3d10_effect_depth_stencil_variable_AsBlend),
    AsDepthStencil: Some(d3d10_effect_depth_stencil_variable_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_depth_stencil_variable_AsRasterizer),
    AsSampler: Some(d3d10_effect_depth_stencil_variable_AsSampler),
    SetRawValue: Some(d3d10_effect_depth_stencil_variable_SetRawValue),
    GetRawValue: Some(d3d10_effect_depth_stencil_variable_GetRawValue),
    GetDepthStencilState: Some(d3d10_effect_depth_stencil_variable_GetDepthStencilState),
    GetBackingStore: Some(d3d10_effect_depth_stencil_variable_GetBackingStore),
};

/// effect.c:9585 `static const ID3D10EffectRasterizerVariableVtbl d3d10_effect_rasterizer_variable_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_rasterizer_variable_vtbl: ID3D10EffectRasterizerVariableVtbl = ID3D10EffectRasterizerVariableVtbl {
    IsValid: Some(d3d10_effect_rasterizer_variable_IsValid),
    GetType: Some(d3d10_effect_rasterizer_variable_GetType),
    GetDesc: Some(d3d10_effect_rasterizer_variable_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_rasterizer_variable_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_rasterizer_variable_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_rasterizer_variable_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_rasterizer_variable_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_rasterizer_variable_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_rasterizer_variable_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_rasterizer_variable_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_rasterizer_variable_AsScalar),
    AsVector: Some(d3d10_effect_rasterizer_variable_AsVector),
    AsMatrix: Some(d3d10_effect_rasterizer_variable_AsMatrix),
    AsString: Some(d3d10_effect_rasterizer_variable_AsString),
    AsShaderResource: Some(d3d10_effect_rasterizer_variable_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_rasterizer_variable_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_rasterizer_variable_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_rasterizer_variable_AsConstantBuffer),
    AsShader: Some(d3d10_effect_rasterizer_variable_AsShader),
    AsBlend: Some(d3d10_effect_rasterizer_variable_AsBlend),
    AsDepthStencil: Some(d3d10_effect_rasterizer_variable_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_rasterizer_variable_AsRasterizer),
    AsSampler: Some(d3d10_effect_rasterizer_variable_AsSampler),
    SetRawValue: Some(d3d10_effect_rasterizer_variable_SetRawValue),
    GetRawValue: Some(d3d10_effect_rasterizer_variable_GetRawValue),
    GetRasterizerState: Some(d3d10_effect_rasterizer_variable_GetRasterizerState),
    GetBackingStore: Some(d3d10_effect_rasterizer_variable_GetBackingStore),
};

/// effect.c:9824 `static const ID3D10EffectSamplerVariableVtbl d3d10_effect_sampler_variable_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_sampler_variable_vtbl: ID3D10EffectSamplerVariableVtbl = ID3D10EffectSamplerVariableVtbl {
    IsValid: Some(d3d10_effect_sampler_variable_IsValid),
    GetType: Some(d3d10_effect_sampler_variable_GetType),
    GetDesc: Some(d3d10_effect_sampler_variable_GetDesc),
    GetAnnotationByIndex: Some(d3d10_effect_sampler_variable_GetAnnotationByIndex),
    GetAnnotationByName: Some(d3d10_effect_sampler_variable_GetAnnotationByName),
    GetMemberByIndex: Some(d3d10_effect_sampler_variable_GetMemberByIndex),
    GetMemberByName: Some(d3d10_effect_sampler_variable_GetMemberByName),
    GetMemberBySemantic: Some(d3d10_effect_sampler_variable_GetMemberBySemantic),
    GetElement: Some(d3d10_effect_sampler_variable_GetElement),
    GetParentConstantBuffer: Some(d3d10_effect_sampler_variable_GetParentConstantBuffer),
    AsScalar: Some(d3d10_effect_sampler_variable_AsScalar),
    AsVector: Some(d3d10_effect_sampler_variable_AsVector),
    AsMatrix: Some(d3d10_effect_sampler_variable_AsMatrix),
    AsString: Some(d3d10_effect_sampler_variable_AsString),
    AsShaderResource: Some(d3d10_effect_sampler_variable_AsShaderResource),
    AsRenderTargetView: Some(d3d10_effect_sampler_variable_AsRenderTargetView),
    AsDepthStencilView: Some(d3d10_effect_sampler_variable_AsDepthStencilView),
    AsConstantBuffer: Some(d3d10_effect_sampler_variable_AsConstantBuffer),
    AsShader: Some(d3d10_effect_sampler_variable_AsShader),
    AsBlend: Some(d3d10_effect_sampler_variable_AsBlend),
    AsDepthStencil: Some(d3d10_effect_sampler_variable_AsDepthStencil),
    AsRasterizer: Some(d3d10_effect_sampler_variable_AsRasterizer),
    AsSampler: Some(d3d10_effect_sampler_variable_AsSampler),
    SetRawValue: Some(d3d10_effect_sampler_variable_SetRawValue),
    GetRawValue: Some(d3d10_effect_sampler_variable_GetRawValue),
    GetSampler: Some(d3d10_effect_sampler_variable_GetSampler),
    GetBackingStore: Some(d3d10_effect_sampler_variable_GetBackingStore),
};

/// effect.c:10026 `static const ID3D10EffectTypeVtbl d3d10_effect_type_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_type_vtbl: ID3D10EffectTypeVtbl = ID3D10EffectTypeVtbl {
    IsValid: Some(d3d10_effect_type_IsValid),
    GetDesc: Some(d3d10_effect_type_GetDesc),
    GetMemberTypeByIndex: Some(d3d10_effect_type_GetMemberTypeByIndex),
    GetMemberTypeByName: Some(d3d10_effect_type_GetMemberTypeByName),
    GetMemberTypeBySemantic: Some(d3d10_effect_type_GetMemberTypeBySemantic),
    GetMemberName: Some(d3d10_effect_type_GetMemberName),
    GetMemberSemantic: Some(d3d10_effect_type_GetMemberSemantic),
};

/// effect.c:10078 `static const ID3D10EffectPoolVtbl d3d10_effect_pool_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_pool_vtbl: ID3D10EffectPoolVtbl = ID3D10EffectPoolVtbl {
    QueryInterface: Some(d3d10_effect_pool_QueryInterface),
    AddRef: Some(d3d10_effect_pool_AddRef),
    Release: Some(d3d10_effect_pool_Release),
    AsEffect: Some(d3d10_effect_pool_AsEffect),
};

/// effect.c:10174 `static const ID3D10EffectVtbl d3d10_effect_pool_effect_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_effect_pool_effect_vtbl: ID3D10EffectVtbl = ID3D10EffectVtbl {
    QueryInterface: Some(d3d10_effect_pool_effect_QueryInterface),
    AddRef: Some(d3d10_effect_AddRef),
    Release: Some(d3d10_effect_Release),
    IsValid: Some(d3d10_effect_IsValid),
    IsPool: Some(d3d10_effect_IsPool),
    GetDevice: Some(d3d10_effect_GetDevice),
    GetDesc: Some(d3d10_effect_GetDesc),
    GetConstantBufferByIndex: Some(d3d10_effect_GetConstantBufferByIndex),
    GetConstantBufferByName: Some(d3d10_effect_GetConstantBufferByName),
    GetVariableByIndex: Some(d3d10_effect_GetVariableByIndex),
    GetVariableByName: Some(d3d10_effect_GetVariableByName),
    GetVariableBySemantic: Some(d3d10_effect_GetVariableBySemantic),
    GetTechniqueByIndex: Some(d3d10_effect_GetTechniqueByIndex),
    GetTechniqueByName: Some(d3d10_effect_GetTechniqueByName),
    Optimize: Some(d3d10_effect_Optimize),
    IsOptimized: Some(d3d10_effect_IsOptimized),
};
