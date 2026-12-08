use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct delegating_vtbl_tag {
    pub vtbl: IUnknownVtbl,
    pub methods: [*const ::core::ffi::c_void; 1021],
}

#[no_mangle]
pub static mut delegating_vtbl: delegating_vtbl_tag = unsafe {
    delegating_vtbl_tag {
        vtbl: IUnknownVtbl {
            QueryInterface: Some(
                delegating_QueryInterface,
            ),
            AddRef: Some(delegating_AddRef),
            Release: Some(delegating_Release),
        },
        methods: [
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction3 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction4 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction5 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction6 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction7 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction8 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction9 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction10 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction11 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction12 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction13 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction14 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction15 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction16 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction17 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction18 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction19 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction20 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction21 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction22 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction23 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction24 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction25 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction26 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction27 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction28 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction29 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction30 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction31 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction32 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction33 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction34 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction35 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction36 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction37 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction38 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction39 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction40 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction41 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction42 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction43 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction44 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction45 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction46 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction47 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction48 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction49 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction50 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction51 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction52 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction53 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction54 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction55 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction56 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction57 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction58 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction59 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction60 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction61 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction62 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction63 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction64 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction65 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction66 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction67 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction68 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction69 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction70 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction71 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction72 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction73 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction74 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction75 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction76 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction77 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction78 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction79 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction80 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction81 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction82 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction83 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction84 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction85 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction86 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction87 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction88 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction89 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction90 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction91 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction92 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction93 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction94 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction95 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction96 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction97 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction98 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction99 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction100 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction101 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction102 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction103 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction104 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction105 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction106 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction107 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction108 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction109 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction110 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction111 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction112 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction113 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction114 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction115 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction116 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction117 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction118 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction119 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction120 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction121 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction122 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction123 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction124 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction125 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction126 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction127 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction128 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction129 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction130 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction131 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction132 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction133 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction134 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction135 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction136 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction137 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction138 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction139 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction140 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction141 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction142 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction143 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction144 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction145 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction146 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction147 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction148 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction149 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction150 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction151 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction152 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction153 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction154 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction155 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction156 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction157 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction158 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction159 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction160 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction161 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction162 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction163 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction164 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction165 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction166 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction167 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction168 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction169 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction170 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction171 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction172 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction173 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction174 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction175 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction176 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction177 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction178 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction179 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction180 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction181 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction182 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction183 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction184 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction185 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction186 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction187 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction188 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction189 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction190 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction191 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction192 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction193 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction194 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction195 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction196 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction197 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction198 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction199 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction200 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction201 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction202 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction203 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction204 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction205 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction206 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction207 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction208 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction209 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction210 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction211 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction212 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction213 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction214 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction215 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction216 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction217 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction218 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction219 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction220 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction221 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction222 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction223 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction224 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction225 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction226 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction227 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction228 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction229 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction230 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction231 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction232 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction233 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction234 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction235 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction236 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction237 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction238 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction239 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction240 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction241 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction242 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction243 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction244 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction245 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction246 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction247 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction248 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction249 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction250 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction251 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction252 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction253 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction254 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction255 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction256 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction257 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction258 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction259 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction260 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction261 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction262 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction263 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction264 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction265 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction266 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction267 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction268 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction269 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction270 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction271 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction272 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction273 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction274 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction275 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction276 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction277 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction278 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction279 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction280 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction281 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction282 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction283 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction284 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction285 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction286 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction287 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction288 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction289 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction290 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction291 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction292 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction293 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction294 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction295 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction296 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction297 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction298 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction299 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction300 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction301 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction302 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction303 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction304 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction305 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction306 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction307 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction308 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction309 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction310 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction311 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction312 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction313 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction314 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction315 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction316 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction317 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction318 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction319 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction320 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction321 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction322 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction323 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction324 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction325 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction326 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction327 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction328 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction329 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction330 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction331 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction332 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction333 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction334 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction335 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction336 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction337 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction338 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction339 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction340 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction341 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction342 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction343 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction344 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction345 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction346 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction347 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction348 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction349 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction350 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction351 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction352 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction353 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction354 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction355 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction356 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction357 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction358 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction359 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction360 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction361 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction362 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction363 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction364 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction365 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction366 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction367 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction368 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction369 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction370 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction371 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction372 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction373 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction374 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction375 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction376 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction377 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction378 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction379 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction380 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction381 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction382 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction383 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction384 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction385 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction386 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction387 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction388 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction389 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction390 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction391 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction392 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction393 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction394 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction395 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction396 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction397 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction398 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction399 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction400 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction401 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction402 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction403 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction404 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction405 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction406 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction407 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction408 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction409 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction410 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction411 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction412 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction413 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction414 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction415 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction416 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction417 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction418 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction419 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction420 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction421 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction422 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction423 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction424 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction425 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction426 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction427 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction428 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction429 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction430 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction431 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction432 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction433 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction434 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction435 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction436 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction437 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction438 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction439 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction440 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction441 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction442 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction443 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction444 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction445 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction446 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction447 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction448 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction449 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction450 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction451 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction452 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction453 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction454 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction455 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction456 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction457 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction458 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction459 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction460 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction461 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction462 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction463 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction464 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction465 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction466 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction467 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction468 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction469 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction470 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction471 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction472 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction473 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction474 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction475 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction476 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction477 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction478 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction479 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction480 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction481 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction482 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction483 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction484 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction485 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction486 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction487 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction488 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction489 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction490 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction491 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction492 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction493 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction494 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction495 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction496 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction497 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction498 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction499 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction500 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction501 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction502 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction503 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction504 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction505 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction506 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction507 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction508 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction509 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction510 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction511 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction512 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction513 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction514 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction515 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction516 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction517 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction518 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction519 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction520 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction521 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction522 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction523 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction524 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction525 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction526 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction527 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction528 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction529 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction530 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction531 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction532 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction533 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction534 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction535 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction536 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction537 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction538 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction539 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction540 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction541 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction542 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction543 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction544 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction545 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction546 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction547 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction548 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction549 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction550 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction551 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction552 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction553 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction554 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction555 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction556 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction557 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction558 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction559 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction560 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction561 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction562 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction563 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction564 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction565 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction566 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction567 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction568 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction569 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction570 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction571 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction572 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction573 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction574 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction575 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction576 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction577 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction578 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction579 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction580 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction581 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction582 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction583 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction584 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction585 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction586 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction587 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction588 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction589 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction590 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction591 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction592 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction593 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction594 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction595 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction596 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction597 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction598 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction599 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction600 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction601 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction602 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction603 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction604 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction605 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction606 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction607 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction608 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction609 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction610 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction611 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction612 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction613 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction614 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction615 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction616 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction617 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction618 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction619 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction620 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction621 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction622 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction623 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction624 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction625 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction626 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction627 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction628 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction629 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction630 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction631 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction632 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction633 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction634 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction635 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction636 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction637 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction638 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction639 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction640 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction641 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction642 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction643 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction644 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction645 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction646 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction647 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction648 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction649 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction650 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction651 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction652 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction653 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction654 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction655 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction656 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction657 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction658 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction659 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction660 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction661 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction662 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction663 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction664 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction665 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction666 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction667 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction668 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction669 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction670 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction671 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction672 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction673 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction674 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction675 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction676 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction677 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction678 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction679 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction680 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction681 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction682 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction683 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction684 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction685 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction686 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction687 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction688 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction689 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction690 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction691 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction692 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction693 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction694 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction695 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction696 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction697 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction698 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction699 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction700 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction701 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction702 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction703 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction704 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction705 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction706 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction707 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction708 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction709 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction710 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction711 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction712 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction713 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction714 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction715 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction716 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction717 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction718 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction719 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction720 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction721 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction722 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction723 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction724 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction725 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction726 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction727 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction728 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction729 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction730 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction731 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction732 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction733 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction734 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction735 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction736 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction737 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction738 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction739 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction740 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction741 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction742 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction743 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction744 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction745 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction746 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction747 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction748 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction749 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction750 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction751 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction752 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction753 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction754 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction755 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction756 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction757 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction758 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction759 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction760 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction761 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction762 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction763 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction764 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction765 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction766 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction767 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction768 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction769 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction770 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction771 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction772 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction773 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction774 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction775 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction776 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction777 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction778 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction779 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction780 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction781 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction782 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction783 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction784 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction785 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction786 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction787 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction788 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction789 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction790 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction791 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction792 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction793 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction794 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction795 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction796 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction797 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction798 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction799 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction800 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction801 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction802 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction803 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction804 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction805 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction806 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction807 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction808 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction809 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction810 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction811 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction812 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction813 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction814 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction815 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction816 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction817 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction818 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction819 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction820 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction821 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction822 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction823 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction824 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction825 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction826 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction827 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction828 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction829 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction830 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction831 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction832 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction833 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction834 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction835 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction836 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction837 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction838 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction839 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction840 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction841 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction842 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction843 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction844 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction845 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction846 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction847 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction848 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction849 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction850 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction851 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction852 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction853 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction854 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction855 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction856 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction857 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction858 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction859 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction860 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction861 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction862 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction863 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction864 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction865 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction866 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction867 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction868 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction869 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction870 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction871 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction872 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction873 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction874 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction875 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction876 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction877 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction878 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction879 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction880 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction881 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction882 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction883 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction884 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction885 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction886 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction887 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction888 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction889 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction890 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction891 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction892 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction893 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction894 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction895 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction896 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction897 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction898 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction899 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction900 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction901 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction902 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction903 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction904 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction905 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction906 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction907 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction908 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction909 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction910 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction911 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction912 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction913 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction914 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction915 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction916 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction917 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction918 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction919 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction920 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction921 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction922 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction923 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction924 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction925 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction926 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction927 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction928 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction929 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction930 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction931 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction932 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction933 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction934 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction935 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction936 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction937 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction938 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction939 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction940 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction941 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction942 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction943 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction944 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction945 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction946 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction947 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction948 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction949 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction950 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction951 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction952 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction953 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction954 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction955 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction956 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction957 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction958 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction959 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction960 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction961 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction962 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction963 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction964 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction965 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction966 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction967 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction968 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction969 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction970 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction971 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction972 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction973 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction974 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction975 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction976 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction977 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction978 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction979 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction980 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction981 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction982 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction983 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction984 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction985 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction986 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction987 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction988 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction989 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction990 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction991 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction992 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction993 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction994 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction995 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction996 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction997 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction998 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction999 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1000 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1001 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1002 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1003 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1004 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1005 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1006 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1007 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1008 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1009 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1010 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1011 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1012 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1013 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1014 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1015 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1016 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1017 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1018 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1019 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1020 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1021 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1022 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
            ::core::mem::transmute::<Option<unsafe extern "C" fn() -> ()>, *mut ::core::ffi::c_void>(
                Some(NdrProxyForwardingFunction1023 as unsafe extern "C" fn() -> ()),
            ) as *const ::core::ffi::c_void,
        ],
    }
};

// File-scope preamble of thunks.c: no data declarations to emit.
// COBJMACROS is a bare flag define. ALL_THUNK_ENTRIES is a T(n) token list consumed by the
// asm macros, not a value. The __ASM_GLOBAL_FUNC blocks and the T(num) macros are assembly
// emission and are not translated. args_stack_to_regs and call_server_func are functions,
// so they belong to the function pass. delegating_vtbl is intentionally omitted per the file's own note.

unsafe extern "system" fn delegating_QueryInterface(pUnk: *mut IUnknown, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    *ppv = pUnk as *mut core::ffi::c_void;
    return S_OK;
}
unsafe extern "system" fn delegating_AddRef(pUnk: *mut IUnknown) -> ULONG {
    1
}
unsafe extern "system" fn delegating_Release(pUnk: *mut IUnknown) -> ULONG {
    1
}

/// thunks.c `args_stack_to_regs` (aarch64; the C's arm32 sign/zero-extension prologue
/// is for a target this tree does not build). Called by `call_server_func`'s aarch64
/// thunk (thunks_asm.rs) to scatter the x86-style argument array `args` into the register
/// image `regs` (x0-x7 then d0-d7) and the outgoing stack `stack`, per the format
/// string's register map -- the inverse of ndr_stubless's `args_regs_to_stack`.
#[cfg(target_arch = "aarch64")]
pub(crate) unsafe extern "C" fn args_stack_to_regs(
    args: *mut *mut c_void,
    regs: *mut *mut c_void,
    stack: *mut *mut c_void,
    header: *const NDR_PROC_PARTIAL_OIF_HEADER,
) {
    const EXT: u32 = core::mem::size_of::<NDR_PROC_HEADER_EXTS>() as u32;
    let ext = header.add(1) as *const NDR_PROC_HEADER_EXTS;

    let ext_size = (*ext).Size as u32;
    if ext_size < EXT + 3 {
        return;
    }
    let mut data = ext.add(1) as *const u8;
    let size = core::cmp::min(ext_size - EXT - 3, *data.add(2) as u32);
    data = data.add(3);
    // C: for (i = pos = 0; i < size; i++, pos++) -- every `continue` still steps both.
    let (mut i, mut pos): (u32, u32) = (0, 0);
    while i < size {
        let d = *data.add(i as usize) as u32;
        if d < 0x80 {
        } else if d < 0x94 {
            *regs.add((d - 0x80) as usize) = *args.add(pos as usize);
        } else if d == 0x9d {
            // repeat
            if i + 3 >= size {
                break;
            }
            let count = *data.add(i as usize + 2) as u32 + ((*data.add(i as usize + 3) as u32) << 8);
            let rel = *data.add(i as usize + 1) as i8 as i32;
            core::ptr::copy_nonoverlapping(
                args.add(pos as usize),
                stack.add(pos.wrapping_add(rel as u32) as usize),
                count as usize,
            );
            pos = pos.wrapping_add(count.wrapping_sub(1));
            i += 3;
        } else if d < 0xa0 {
        } else {
            *stack.add(pos.wrapping_add(d as u8 as i8 as i32 as u32) as usize) = *args.add(pos as usize);
        }
        i += 1;
        pos = pos.wrapping_add(1);
    }
}
