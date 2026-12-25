use crate::d3dx10_43::r#async::load_file;
use crate::d3dx10_43::r#async::load_resourceA;
use crate::d3dx10_43::r#async::load_resourceW;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const D3DERR_INVALIDCALL: HRESULT = 0x8876086c_u32 as i32;

unsafe extern "C" fn create_effect(
    data: *const core::ffi::c_void,
    datasize: SIZE_T,
    filename: *const core::ffi::c_char,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    profile: *const core::ffi::c_char,
    shader_flags: UINT,
    effect_flags: UINT,
    device: *mut ID3D10Device,
    effect_pool: *mut ID3D10EffectPool,
    effect: *mut *mut ID3D10Effect,
    errors: *mut *mut ID3D10Blob,
) -> HRESULT {
    let dxbc: [core::ffi::c_char; 4] = [
        b'D' as core::ffi::c_char,
        b'X' as core::ffi::c_char,
        b'B' as core::ffi::c_char,
        b'C' as core::ffi::c_char,
    ];
    let mut code: *mut ID3D10Blob = core::ptr::null_mut();
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: SIZE_T = 0;
    let mut hr: HRESULT = 0;

    if data.is_null() || device.is_null() {
        return E_FAIL;
    }

    if !errors.is_null() {
        *errors = core::ptr::null_mut();
    }

    buffer = data as *mut core::ffi::c_void;
    size = datasize;

    // Effect is not compiled.
    if (datasize as usize) < core::mem::size_of::<[core::ffi::c_char; 4]>()
        || memcmp(
            &raw const dxbc as *const core::ffi::c_char as *const core::ffi::c_void,
            data,
            (core::mem::size_of::<[core::ffi::c_char; 4]>() as SIZE_T) as _,
        ) != 0
    {
        if profile.is_null() {
            return D3DERR_INVALIDCALL;
        }
        hr = D3DCompile(
            data,
            datasize,
            filename,
            defines as *const D3D_SHADER_MACRO,
            include as *mut ID3DInclude,
            b"main\0".as_ptr() as *const core::ffi::c_char,
            profile,
            shader_flags,
            effect_flags,
            &raw mut code,
            errors as *mut *mut ID3DBlob,
        );
        if hr < 0 {
            WARN!(
                "Effect compilation failed, hr %#lx.\n",
                hr
            );
            return hr;
        }
        buffer = ID3D10Blob_GetBufferPointer(code);
        size = ID3D10Blob_GetBufferSize(code);
    }

    hr = D3D10CreateEffectFromMemory(buffer, size, effect_flags, device, effect_pool, effect);

    if !code.is_null() {
        ID3D10Blob_Release(code);
    }
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateEffectFromMemory(
    data: *const core::ffi::c_void,
    datasize: SIZE_T,
    filename: *const core::ffi::c_char,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    profile: *const core::ffi::c_char,
    shader_flags: UINT,
    effect_flags: UINT,
    device: *mut ID3D10Device,
    effect_pool: *mut ID3D10EffectPool,
    pump: *mut ID3DX10ThreadPump,
    effect: *mut *mut ID3D10Effect,
    errors: *mut *mut ID3D10Blob,
    hresult: *mut HRESULT,
) -> HRESULT {
    let mut include = include;

    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        TRACE!(
            "data %p, datasize %Iu, filename %s, defines %p, include %p, profile %s, shader_flags %#x,effect_flags %#x, device %p, effect_pool %p, pump %p, effect %p, errors %p, hresult %p.\n",
            data,
            datasize,
            debugstr_a(filename),
            defines,
            include,
            debugstr_a(profile),
            shader_flags,
            effect_flags,
            device,
            effect_pool,
            pump,
            effect,
            errors,
            hresult,
        );
    }

    if !pump.is_null() {
        FIXME!("Asynchronous mode is not supported.\n");
    }

    if include.is_null() {
        include = D3D_COMPILE_STANDARD_FILE_INCLUDE as *mut ID3D10Include;
    }

    create_effect(
        data,
        datasize,
        filename,
        defines,
        include,
        profile,
        shader_flags,
        effect_flags,
        device,
        effect_pool,
        effect,
        errors,
    )
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateEffectFromFileW(
    filename: *const WCHAR,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    profile: *const ::core::ffi::c_char,
    shader_flags: UINT,
    effect_flags: UINT,
    device: *mut ID3D10Device,
    effect_pool: *mut ID3D10EffectPool,
    pump: *mut ID3DX10ThreadPump,
    effect: *mut *mut ID3D10Effect,
    errors: *mut *mut ID3D10Blob,
    hresult: *mut HRESULT,
) -> HRESULT {
    let mut filename_a: [::core::ffi::c_char; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut buffer: *mut ::core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0 as DWORD;
    let mut hr: HRESULT;
    let mut include = include;

    WINE_TRACE!("filename %s, defines %p, include %p, profile %s, shader_flags %#x, effect_flags %#x, device %p, effect_pool %p, pump %p, effect %p, errors %p, hresult %p.\n", debugstr_w(filename), defines, include, debugstr_a(profile), shader_flags, effect_flags, device, effect_pool, pump, effect, errors, hresult);

    if filename.is_null() {
        return E_FAIL as HRESULT;
    }

    if !pump.is_null() {
        WINE_FIXME!("Asynchronous mode is not supported.\n");
    }

    if include.is_null() {
        include = D3D_COMPILE_STANDARD_FILE_INCLUDE as *mut ID3D10Include;
    }

    hr = load_file(filename, &raw mut buffer, &raw mut size);
    if hr >= 0 as HRESULT {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            filename as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            &raw mut filename_a as LPSTR,
            core::mem::size_of::<[::core::ffi::c_char; (MAX_PATH) as _]>() as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        hr = create_effect(
            buffer,
            size as SIZE_T,
            &raw mut filename_a as *mut ::core::ffi::c_char,
            defines,
            include,
            profile,
            shader_flags,
            effect_flags,
            device,
            effect_pool,
            effect,
            errors,
        );
        free(buffer);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateEffectFromFileA(
    filename: *const i8,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    profile: *const i8,
    shader_flags: UINT,
    effect_flags: UINT,
    device: *mut ID3D10Device,
    effect_pool: *mut ID3D10EffectPool,
    pump: *mut ID3DX10ThreadPump,
    effect: *mut *mut ID3D10Effect,
    errors: *mut *mut ID3D10Blob,
    hresult: *mut HRESULT,
) -> HRESULT {
    let mut filenameW: *mut WCHAR;
    let mut hr: HRESULT;
    let mut len: i32;

    if filename.is_null() {
        return E_FAIL;
    }

    len = MultiByteToWideChar(CP_ACP, 0, filename as LPCSTR, -(1 as i32), core::ptr::null_mut::<WCHAR>(), 0 as i32);
    filenameW = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    if filenameW.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(CP_ACP, 0, filename as LPCSTR, -(1 as i32), filenameW as LPWSTR, len);

    hr = D3DX10CreateEffectFromFileW(filenameW, defines, include, profile, shader_flags, effect_flags, device, effect_pool, pump, effect, errors, hresult);
    free(filenameW as *mut core::ffi::c_void);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateEffectFromResourceA(
    module: HMODULE,
    resource_name: *const i8,
    filename: *const i8,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    profile: *const i8,
    shader_flags: UINT,
    effect_flags: UINT,
    device: *mut ID3D10Device,
    effect_pool: *mut ID3D10EffectPool,
    pump: *mut ID3DX10ThreadPump,
    effect: *mut *mut ID3D10Effect,
    errors: *mut *mut ID3D10Blob,
    hresult: *mut HRESULT,
) -> HRESULT {
    let mut data: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut hr: HRESULT;

    hr = load_resourceA(module, resource_name, &mut data, &mut size);
    if hr < 0 {
        return hr;
    }

    return create_effect(
        data,
        size as SIZE_T,
        filename,
        defines,
        include,
        profile,
        shader_flags,
        effect_flags,
        device,
        effect_pool,
        effect,
        errors,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateEffectFromResourceW(
    module: HMODULE,
    resource_name: *const WCHAR,
    filenameW: *const WCHAR,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    profile: *const i8,
    shader_flags: UINT,
    effect_flags: UINT,
    device: *mut ID3D10Device,
    effect_pool: *mut ID3D10EffectPool,
    pump: *mut ID3DX10ThreadPump,
    effect: *mut *mut ID3D10Effect,
    errors: *mut *mut ID3D10Blob,
    hresult: *mut HRESULT,
) -> HRESULT {
    let mut filename: *mut i8 = core::ptr::null_mut();
    let mut data: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut hr: HRESULT;
    let mut len: i32;

    hr = load_resourceW(module, resource_name, &raw mut data, &raw mut size);
    if (hr) < 0 {
        return hr;
    }

    if !filenameW.is_null() {
        len = WideCharToMultiByte(
            CP_ACP,
            0,
            filenameW,
            -1,
            core::ptr::null_mut(),
            0,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
        filename = malloc(len as usize) as *mut i8;
        if filename.is_null() {
            return E_OUTOFMEMORY;
        }
        WideCharToMultiByte(
            CP_ACP,
            0,
            filenameW,
            -1,
            filename,
            len,
            core::ptr::null(),
            core::ptr::null_mut(),
        );
    }

    hr = create_effect(
        data,
        (size) as SIZE_T,
        filename,
        defines,
        include,
        profile,
        shader_flags,
        effect_flags,
        device,
        effect_pool,
        effect,
        errors,
    );
    free(filename as *mut core::ffi::c_void);
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10PreprocessShaderFromMemory(
    data: *const i8,
    data_size: SIZE_T,
    filename: *const i8,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3DInclude,
    pump: *mut ID3DX10ThreadPump,
    shader_text: *mut *mut ID3D10Blob,
    errors: *mut *mut ID3D10Blob,
    hresult: *mut HRESULT,
) -> HRESULT {
    let mut hr: HRESULT;

    if data.is_null() {
        return E_FAIL;
    }

    if !pump.is_null() {
        FIXME!("Unimplemented ID3DX10ThreadPump handling.\n");
    }

    hr = D3DPreprocess(
        data as *const core::ffi::c_void,
        data_size,
        filename,
        defines as *const D3D_SHADER_MACRO,
        include,
        shader_text as *mut *mut ID3DBlob,
        errors as *mut *mut ID3DBlob,
    );
    if !hresult.is_null() {
        *hresult = hr;
    }
    return hr;
}
