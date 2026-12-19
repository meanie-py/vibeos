//! The six GUIDs register.c defines as a side effect of `#define ATL_INITGUID` before
//! `atliface.h` (values from the generated build-*/sdk/include/psdk/atliface.h). register.c
//! uses none of them; atl takes CLSID_Registrar and IID_IRegistrar from here, since nothing
//! else in its link defines them. The C emitted them `selectany`; nothing else defines them,
//! so plain definitions are equivalent.

#[repr(C)]
pub struct GUID {
    pub Data1: u32,
    pub Data2: u16,
    pub Data3: u16,
    pub Data4: [u8; 8],
}

#[no_mangle]
pub static IID_IRegistrarBase: GUID =
    GUID { Data1: 0xe21f8a85, Data2: 0xb05d, Data3: 0x4243, Data4: [0x81, 0x83, 0xc7, 0xcb, 0x40, 0x55, 0x88, 0xf7] };
#[no_mangle]
pub static IID_IRegistrar: GUID =
    GUID { Data1: 0x44ec053b, Data2: 0x400f, Data3: 0x11d0, Data4: [0x9d, 0xcd, 0x00, 0xa0, 0xc9, 0x03, 0x91, 0xd3] };
#[no_mangle]
pub static IID_IDocHostUIHandlerDispatch: GUID =
    GUID { Data1: 0x425b5af0, Data2: 0x65f1, Data3: 0x11d1, Data4: [0x96, 0x11, 0x00, 0x00, 0xf8, 0x1e, 0x0d, 0x0d] };
#[no_mangle]
pub static IID_IAxWinAmbientDispatch: GUID =
    GUID { Data1: 0xb6ea2051, Data2: 0x048a, Data3: 0x11d1, Data4: [0x82, 0xb9, 0x00, 0xc0, 0x4f, 0xb9, 0x94, 0x2e] };
#[no_mangle]
pub static IID_IAxWinAmbientDispatchEx: GUID =
    GUID { Data1: 0xb2d0778b, Data2: 0xac99, Data3: 0x4c58, Data4: [0xa5, 0xc8, 0xe7, 0x72, 0x4e, 0x53, 0x16, 0xb5] };
#[no_mangle]
pub static CLSID_Registrar: GUID =
    GUID { Data1: 0x44ec053a, Data2: 0x400f, Data3: 0x11d0, Data4: [0x9d, 0xcd, 0x00, 0xa0, 0xc9, 0x03, 0x91, 0xd3] };
