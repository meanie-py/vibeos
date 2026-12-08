use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut wrapper_vtbl: [*const ::core::ffi::c_void; 100] = unsafe {
    [
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut IUnknown,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
            >,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_QueryInterface
                as unsafe extern "C" fn(
                    *mut IUnknown,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_AddRef as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_Release as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_3 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_4 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_5 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_6 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_7 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_8 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_9 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_10 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_11 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_12 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_13 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_14 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_15 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_16 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_17 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_18 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_19 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_20 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_21 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_22 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_23 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_24 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_25 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_26 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_27 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_28 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_29 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_30 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_31 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_32 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_33 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_34 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_35 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_36 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_37 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_38 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_39 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_40 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_41 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_42 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_43 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_44 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_45 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_46 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_47 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_48 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_49 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_50 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_51 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_52 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_53 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_54 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_55 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_56 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_57 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_58 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_59 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_60 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_61 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_62 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_63 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_64 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_65 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_66 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_67 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_68 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_69 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_70 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_71 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_72 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_73 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_74 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_75 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_76 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_77 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_78 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_79 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_80 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_81 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_82 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_83 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_84 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_85 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_86 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_87 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_88 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_89 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_90 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_91 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_92 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_93 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_94 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_95 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_96 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_97 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_98 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut IUnknown) -> HRESULT>,
            *const ::core::ffi::c_void,
        >(Some(
            wrapper_func_99 as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        )),
    ]
};

#[repr(C)]
pub struct iface_wrapper_t {
    pub IUnknown_iface: IUnknown,
    pub iface: *mut IUnknown,
    pub ref_unk: *mut IUnknown,
    pub ref_: LONG,
}

pub type Piface_wrapper_t = *mut iface_wrapper_t;
unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut iface_wrapper_t {
    (iface as usize).wrapping_sub(
        core::ptr::addr_of_mut!((*core::ptr::null_mut::<iface_wrapper_t>()).IUnknown_iface) as usize,
    ) as *mut iface_wrapper_t
}

unsafe extern "system" fn wrapper_QueryInterface(iface: *mut IUnknown, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut iface_wrapper_t = impl_from_IUnknown(iface);

    return IUnknown_QueryInterface((*This).ref_unk, riid, ppv);
}

unsafe extern "system" fn wrapper_AddRef(iface: *mut IUnknown) -> HRESULT {
    let This: *mut iface_wrapper_t = impl_from_IUnknown(iface);
    let ref_0: LONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut LONG);

    return ref_0 as HRESULT;
}

unsafe extern "system" fn wrapper_Release(iface: *mut IUnknown) -> HRESULT {
    let This: *mut iface_wrapper_t = impl_from_IUnknown(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        IUnknown_Release((*This).iface);
        IUnknown_Release((*This).ref_unk);
        heap_free(This as *mut core::ffi::c_void);
    }

    return ref_ as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn wrap_iface(iface: *mut IUnknown, ref_unk: *mut IUnknown, ret: *mut *mut IUnknown) -> HRESULT {
    let mut wrapper: *mut iface_wrapper_t = core::ptr::null_mut();

    wrapper = heap_alloc(core::mem::size_of::<iface_wrapper_t>() as size_t) as *mut iface_wrapper_t;
    if wrapper.is_null() {
        return E_OUTOFMEMORY;
    }

    (*wrapper).IUnknown_iface.lpVtbl = core::ptr::addr_of_mut!(wrapper_vtbl) as *const IUnknownVtbl;
    (*wrapper).ref_ = 1;

    IUnknown_AddRef(iface);
    (*wrapper).iface = iface;

    IUnknown_AddRef(ref_unk);
    (*wrapper).ref_unk = ref_unk;

    *ret = core::ptr::addr_of_mut!((*wrapper).IUnknown_iface);
    return S_OK;
}
